// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-objects-inl.h, src/objects/js-temporal-objects.cc, src/objects/js-temporal-objects.h

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser::{Construct, ConstructCopy};
use crate::experimental::redline::fast::scope;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_maybe::{
    Maybe, MaybeVoid, MoveTo, NULL_MAYBE, New, New_2, just, just_2, just_3, just_4, just_move, just_move_2,
    just_move_3, just_move_4, just_void,
};
use crate::include::v8_platform::Platform;
use crate::lib::absl::numeric::int128::{int128, uint128, uint128_high64, uint128_low64};
use crate::lib::absl::numeric::int128_have_intrinsic::mul;
use crate::lib::algorithm::{clamp, transform_i8_fn};
use crate::lib::array::{ArrayStringView21, ArrayUnitValue, array, to_array_2, to_array_3, to_array_4};
use crate::lib::ctype::tolower;
use crate::lib::functional::{
    __policy_storage, function_25, function_26, function_27, function_28, function_29, function_30, function_31,
    function_32, function_33, function_34, function_35, function_36, function_37, function_38, function_5,
};
use crate::lib::math::{isfinite_f64, isinf_f64, isnan_f64};
use crate::lib::memory::{
    New_4, SharedPtrPointerVtable, UniquePtrDuration, UniquePtrInstant, UniquePtrParsedDate, UniquePtrParsedDateTime,
    UniquePtrParsedZonedDateTime, UniquePtrPlainDate, UniquePtrPlainDateTime, UniquePtrPlainMonthDay,
    UniquePtrPlainTime, UniquePtrPlainYearMonth, UniquePtrZonedDateTime, allocator, default_delete, shared_ptr,
    unique_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalCopyAssignBaseStringView, OptionalCopyBaseStringView, OptionalDestructBaseStringView,
    OptionalDestructBaseTrue, OptionalMoveAssignBaseStringView, OptionalMoveBaseOwnedRelativeTo,
    OptionalMoveBaseStringView, OptionalMoveBaseTimeZone, OptionalMoveBaseU16, OptionalMoveBaseU8,
    OptionalMoveBaseUCollationResult, OptionalMoveBaseUnitValue, OptionalStorageBaseStringBasicString,
    OptionalStorageBaseStringView, OptionalStorageBaseTimeZone, OptionalStorageBaseU16, OptionalStorageBaseU8,
    OptionalStorageBaseUCollationResult, OptionalStorageBaseUnitValue, OptionalStringBasicString, OptionalStringView,
    __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base, __optional_move_assign_base,
    __optional_move_base, make_optional, nullopt_t, optional, optional_2,
};
use crate::lib::span::{SpanStringViewBasicStringViewConst, SpanUnitValue, span};
use crate::lib::string::{CharTraitsI8, CharTraitsU16, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::ArithmeticOverflow;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DifferenceSettings::DifferenceSettings;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Disambiguation::Disambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayCalendar::{DisplayCalendar,
DisplayCalendarValue};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayOffset::{DisplayOffset,
DisplayOffsetValue};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::DisplayTimeZone::{DisplayTimeZone,
DisplayTimeZoneValue};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ErrorKind::TemporalRsErrorKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::I128Nanoseconds::I128Nanoseconds;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Instant::Instant;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OffsetDisambiguation::OffsetDisambiguation;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::OwnedRelativeTo::OwnedRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDate::ParsedDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedDateTime::ParsedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ParsedZonedDateTime::ParsedZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDate::PartialDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDateTime::PartialDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialDuration::PartialDuration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialTime::PartialTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PartialZonedDateTime::PartialZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::{
    Day, Month, PlainDate, With, Year,
};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::{Hour,
Microsecond, Millisecond, Minute, Nanosecond, PlainDateTime, Second};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::Precision;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::TemporalRsRelativeTo;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingMode::RoundingMode;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RoundingOptions::RoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Sign::TemporalRsSign;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TemporalError::TemporalError;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TimeZone::TimeZone;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ToStringRoundingOptions::ToStringRoundingOptions;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::TransitionDirection::TransitionDirection;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Unit::Unit;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::diplomat_runtime::{Err,
Ok, ResultString, ResultTimeZone, result};
use crate::lib::variant::{
    AccessUnion, CopyAssignmentTriviallyAvailable, GetAlt_4, GetAlt_5, ImplString, ImplTimeZone, UnionBool, UnionI8Ok,
    UnionOk, UnionStringOk, UnionTimeZone, __base_2, __impl, __traits_3, variant_2,
};
use crate::src::api::api::{Utils, to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag};
use crate::src::base::flags;
use crate::src::base::flags::{FlagsBytecodeGraphBuilderFlag, bitand_4};
use crate::src::base::logging::check;
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{
    Check, DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::{AllocationType, ShouldThrow, ToPrimitiveHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::array::to_array;
use crate::src::copies::lib::functional::{ref_, reference_wrapper};
use crate::src::copies::lib::optional::{eq_v_unit, eq_v_unit_value};
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception_2, assign_return_on_exception_3, assign_return_on_exception_4,
    move_return_on_exception, throw_new_error_2,
};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleHeapNumber, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle, MaybeDirectHandleJSTemporalZonedDateTime, MaybeDirectHandleNumber, NULL_MAYBE_HANDLE,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::init::v8::V8;
use crate::src::objects::{casting, heap_object, instance_type};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::{Context, NativeContext};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{
    HeapObject, is_js_receiver, is_js_temporal_duration, is_js_temporal_instant, is_string,
};
use crate::src::objects::instance_type::{
    is_js_temporal_plain_date, is_js_temporal_plain_date_time, is_js_temporal_plain_month_day,
    is_js_temporal_plain_time, is_js_temporal_plain_year_month, is_js_temporal_zoned_date_time,
};
use crate::src::objects::intl_objects::{Call, Intl};
use crate::src::objects::js_date_time_format::{DefaultsOption, JSDateTimeFormat, RequiredOption};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_temporal_helpers::{DurationRecord, TimeDurationRecord};
use crate::src::objects::js_temporal_zoneinfo64::ZoneInfo64Provider;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr, Create};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::{is_heap_object, is_heap_object_heap_object, is_number};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Null, Oddball};
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::option_utils::{
    get_options_object, get_string_option_string_view, get_string_option_string_view_unit_value,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::string_forwarding_table::OperatorDelete;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedNumber, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Union;
use crate::src::strings::string_builder::IncrementalStringBuilder;

/// When populating this list, consider also adding the field to
/// js-temporal-objects.tq, adding DEFINE_ACCESSORS_FOR_RUST_WRAPPER
/// to js-temporal-objects.cc, and adding an ACCESSORS entry to
/// js-temporal-objects-inl.h
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedInstant {
    pub _empty: u8,
}

impl TypeIdForManagedInstant {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalInstant;
}

pub static VALUE_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedInstant::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedDuration {
    pub _empty: u8,
}

impl TypeIdForManagedDuration {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalDuration;
}

pub static VALUE_2_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedDuration::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedPlainDate {
    pub _empty: u8,
}

impl TypeIdForManagedPlainDate {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalPlainDate;
}

pub static VALUE_3_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedPlainDate::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedPlainDateTime {
    pub _empty: u8,
}

impl TypeIdForManagedPlainDateTime {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalPlainDateTime;
}

pub static VALUE_4_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedPlainDateTime::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedPlainMonthDay {
    pub _empty: u8,
}

impl TypeIdForManagedPlainMonthDay {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalPlainMonthDay;
}

pub static VALUE_5_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedPlainMonthDay::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedPlainTime {
    pub _empty: u8,
}

impl TypeIdForManagedPlainTime {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalPlainTime;
}

pub static VALUE_6_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedPlainTime::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedPlainYearMonth {
    pub _empty: u8,
}

impl TypeIdForManagedPlainYearMonth {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalPlainYearMonth;
}

pub static VALUE_7_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedPlainYearMonth::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeIdForManagedZonedDateTime {
    pub _empty: u8,
}

impl TypeIdForManagedZonedDateTime {
    pub const VALUE: ManagedTypeId = ManagedTypeId::TemporalZonedDateTime;
}

pub static VALUE_8_STATIC: rt::Const<ManagedTypeId> = rt::Const::new(TypeIdForManagedZonedDateTime::VALUE);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalDuration {
    pub base: JSObject,
    pub duration: TaggedMember<CppGCManaged<Duration>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalInstant {
    pub base: JSObject,
    pub instant: TaggedMember<CppGCManaged<Instant>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainDate {
    pub base: JSObject,
    pub date: TaggedMember<CppGCManaged<PlainDate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainDateTime {
    pub base: JSObject,
    pub date_time: TaggedMember<CppGCManaged<PlainDateTime>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainMonthDay {
    pub base: JSObject,
    pub month_day: TaggedMember<CppGCManaged<PlainMonthDay>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainTime {
    pub base: JSObject,
    pub time: TaggedMember<CppGCManaged<PlainTime>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainYearMonth {
    pub base: JSObject,
    pub year_month: TaggedMember<CppGCManaged<PlainYearMonth>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalZonedDateTime {
    pub base: JSObject,
    pub zoned_date_time: TaggedMember<CppGCManaged<ZonedDateTime>>,
}

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn instant(this: *const Self) -> Tagged<CppGCManaged<Instant>> { (*this).instant.load() }

    #[inline]
    pub unsafe fn set_instant(this: *mut Self, value: Tagged<CppGCManaged<Instant>>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManaged<Instant>>>::store(
            &raw mut (*this).instant,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn duration(this: *const Self) -> Tagged<CppGCManaged<Duration>> { (*this).duration.load() }

    #[inline]
    pub unsafe fn set_duration(this: *mut Self, value: Tagged<CppGCManaged<Duration>>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManaged<Duration>>>::store(
            &raw mut (*this).duration,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn date(this: *const Self) -> Tagged<CppGCManaged<PlainDate>> { (*this).date.load() }

    #[inline]
    pub unsafe fn set_date(this: *mut Self, value: Tagged<CppGCManaged<PlainDate>>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManaged<PlainDate>>>::store(
            &raw mut (*this).date,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn date_time(this: *const Self) -> Tagged<CppGCManaged<PlainDateTime>> { (*this).date_time.load() }

    #[inline]
    pub unsafe fn set_date_time(this: *mut Self, value: Tagged<CppGCManaged<PlainDateTime>>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManaged<PlainDateTime>>>::store(
            &raw mut (*this).date_time,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn month_day(this: *const Self) -> Tagged<CppGCManaged<PlainMonthDay>> { (*this).month_day.load() }

    #[inline]
    pub unsafe fn set_month_day(this: *mut Self, value: Tagged<CppGCManaged<PlainMonthDay>>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManaged<PlainMonthDay>>>::store(
            &raw mut (*this).month_day,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn set_time(this: *mut Self, value: Tagged<CppGCManaged<PlainTime>>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManaged<PlainTime>>>::store(
            &raw mut (*this).time,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn time(this: *const Self) -> Tagged<CppGCManaged<PlainTime>> { (*this).time.load() }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn set_year_month(this: *mut Self, value: Tagged<CppGCManaged<PlainYearMonth>>, mode: WriteBarrierMode) {
        <TaggedMember<CppGCManaged<PlainYearMonth>>>::store(
            &raw mut (*this).year_month,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn year_month(this: *const Self) -> Tagged<CppGCManaged<PlainYearMonth>> { (*this).year_month.load() }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn set_zoned_date_time(
        this: *mut Self,
        value: Tagged<CppGCManaged<ZonedDateTime>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<CppGCManaged<ZonedDateTime>>>::store(
            &raw mut (*this).zoned_date_time,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn zoned_date_time(this: *const Self) -> Tagged<CppGCManaged<ZonedDateTime>> {
        (*this).zoned_date_time.load()
    }
}

pub trait GetConstructorTarget: Sized {
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction>;
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::temporal_duration_function(Isolate::native_context(isolate).arrow().arrow() as *const Context),
            ),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalDuration {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalDuration::get_constructor_target(isolate)
    }
}

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(Context::temporal_instant_function(
                Isolate::native_context(isolate).arrow().arrow() as *const Context,
            )),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalInstant {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalInstant::get_constructor_target(isolate)
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::temporal_plain_date_function(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                ),
            ),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalPlainDate {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalPlainDate::get_constructor_target(isolate)
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::temporal_plain_date_time_function(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                ),
            ),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalPlainDateTime {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalPlainDateTime::get_constructor_target(isolate)
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::temporal_plain_month_day_function(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                ),
            ),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalPlainMonthDay {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalPlainMonthDay::get_constructor_target(isolate)
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::temporal_plain_time_function(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                ),
            ),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalPlainTime {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalPlainTime::get_constructor_target(isolate)
    }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::temporal_plain_year_month_function(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                ),
            ),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalPlainYearMonth {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalPlainYearMonth::get_constructor_target(isolate)
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        DirectHandle::<JSFunction>::with_object(
            cast::<Tagged<JSFunction>, Tagged<JSFunction>, JSFunction, JSFunction>(
                Context::temporal_zoned_date_time_function(
                    Isolate::native_context(isolate).arrow().arrow() as *const Context
                ),
            ),
            isolate,
        )
    }
}

impl GetConstructorTarget for JSTemporalZonedDateTime {
    #[inline(always)]
    unsafe fn get_constructor_target(isolate: *mut Isolate) -> DirectHandle<JSFunction> {
        JSTemporalZonedDateTime::get_constructor_target(isolate)
    }
}

pub trait InitializeWithWrappedRustValue<T>: Sized {
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<T>>);
}

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<Instant>>) {
        Self::set_instant(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

pub trait WrappedRust_2<T>: Sized {
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<T>;
}

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<Instant> {
        CppGCManaged::<Instant>::ptr::<{ TypeIdForManagedInstant::VALUE as u32 }>(Self::instant(this).arrow())
    }
}

impl InitializeWithWrappedRustValue<Instant> for JSTemporalInstant {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<Instant>>) {
        JSTemporalInstant::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust_2<Instant> for JSTemporalInstant {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<Instant> { JSTemporalInstant::wrapped_rust(this) }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<Duration>>) {
        Self::set_duration(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<Duration> {
        CppGCManaged::<Duration>::ptr::<{ TypeIdForManagedDuration::VALUE as u32 }>(Self::duration(this).arrow())
    }
}

impl InitializeWithWrappedRustValue<Duration> for JSTemporalDuration {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<Duration>>) {
        JSTemporalDuration::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust_2<Duration> for JSTemporalDuration {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<Duration> { JSTemporalDuration::wrapped_rust(this) }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainDate>>) {
        Self::set_date(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

pub trait WrappedRust<T>: Sized {
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<T>;
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainDate> {
        CppGCManaged::<PlainDate>::ptr::<{ TypeIdForManagedPlainDate::VALUE as u32 }>(Self::date(this).arrow())
    }
}

impl InitializeWithWrappedRustValue<PlainDate> for JSTemporalPlainDate {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainDate>>) {
        JSTemporalPlainDate::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust<PlainDate> for JSTemporalPlainDate {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainDate> { JSTemporalPlainDate::wrapped_rust(this) }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainDateTime>>) {
        Self::set_date_time(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainDateTime> {
        CppGCManaged::<PlainDateTime>::ptr::<{ TypeIdForManagedPlainDateTime::VALUE as u32 }>(
            Self::date_time(this).arrow(),
        )
    }
}

impl InitializeWithWrappedRustValue<PlainDateTime> for JSTemporalPlainDateTime {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainDateTime>>) {
        JSTemporalPlainDateTime::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust<PlainDateTime> for JSTemporalPlainDateTime {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainDateTime> {
        JSTemporalPlainDateTime::wrapped_rust(this)
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainMonthDay>>) {
        Self::set_month_day(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainMonthDay> {
        CppGCManaged::<PlainMonthDay>::ptr::<{ TypeIdForManagedPlainMonthDay::VALUE as u32 }>(
            Self::month_day(this).arrow(),
        )
    }
}

impl InitializeWithWrappedRustValue<PlainMonthDay> for JSTemporalPlainMonthDay {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainMonthDay>>) {
        JSTemporalPlainMonthDay::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust<PlainMonthDay> for JSTemporalPlainMonthDay {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainMonthDay> {
        JSTemporalPlainMonthDay::wrapped_rust(this)
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainTime>>) {
        Self::set_time(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainTime> {
        CppGCManaged::<PlainTime>::ptr::<{ TypeIdForManagedPlainTime::VALUE as u32 }>(Self::time(this).arrow())
    }
}

impl InitializeWithWrappedRustValue<PlainTime> for JSTemporalPlainTime {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainTime>>) {
        JSTemporalPlainTime::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust_2<PlainTime> for JSTemporalPlainTime {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainTime> { JSTemporalPlainTime::wrapped_rust(this) }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainYearMonth>>) {
        Self::set_year_month(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainYearMonth> {
        CppGCManaged::<PlainYearMonth>::ptr::<{ TypeIdForManagedPlainYearMonth::VALUE as u32 }>(
            Self::year_month(this).arrow(),
        )
    }
}

impl InitializeWithWrappedRustValue<PlainYearMonth> for JSTemporalPlainYearMonth {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<PlainYearMonth>>) {
        JSTemporalPlainYearMonth::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust<PlainYearMonth> for JSTemporalPlainYearMonth {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<PlainYearMonth> {
        JSTemporalPlainYearMonth::wrapped_rust(this)
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<ZonedDateTime>>) {
        Self::set_zoned_date_time(this, handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<ZonedDateTime> {
        CppGCManaged::<ZonedDateTime>::ptr::<{ TypeIdForManagedZonedDateTime::VALUE as u32 }>(
            Self::zoned_date_time(this).arrow(),
        )
    }
}

impl InitializeWithWrappedRustValue<ZonedDateTime> for JSTemporalZonedDateTime {
    #[inline(always)]
    unsafe fn initialize_with_wrapped_rust_value(this: *mut Self, handle: Tagged<CppGCManaged<ZonedDateTime>>) {
        JSTemporalZonedDateTime::initialize_with_wrapped_rust_value(this, handle)
    }
}

impl WrappedRust<ZonedDateTime> for JSTemporalZonedDateTime {
    #[inline(always)]
    unsafe fn wrapped_rust(this: *const Self) -> CppGCManagedPtr<ZonedDateTime> {
        JSTemporalZonedDateTime::wrapped_rust(this)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-GetTemporalUnit
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnitGroup {
    Date,
    Time,
    DateTime,
}

/// Default value as used by get_temporal_unit_valued_option
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefaultValue {
    Unset,
    Required,
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltimerecord
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Completeness {
    Complete,
    Partial,
}

/// Convenience method for getting the timezone provider
pub unsafe fn time_zone_provider() -> *mut Provider { ZoneInfo64Provider::provider(ZoneInfo64Provider::singleton()) }

/// Common error strings
pub static INVALID_ISO_DATE: rt::Const<[i8; 18]> = rt::Const::new(rt::chars(b"Invalid ISO date."));

pub static INVALID_TIME: rt::Const<[i8; 13]> = rt::Const::new(rt::chars(b"Invalid time"));

pub static FINITE_INTEGER: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"Expected finite integer."));

pub static INTEGER_OUT_OF_RANGE: rt::Const<[i8; 22]> = rt::Const::new(rt::chars(b"Integer out of range."));

pub static OPTION_MUST_BE_OBJECT: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"Option must be object:"));

pub static CALENDAR_MUST_BE_STRING: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"Calendar must be string."));

pub static ROUND_TO_MISSING: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Must specify a roundTo parameter."));

pub static ROUND_TO_MUST_BE_OBJECT: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"roundTo must be an object."));

pub static YEAR_MUST_BE_OBJECT: rt::Const<[i8; 33]> = rt::Const::new(rt::chars(b"year argument must be an object."));

pub static TIME_ZONE_MISSING: rt::Const<[i8; 24]> = rt::Const::new(rt::chars(b"Must specify time zone."));

pub static WITH_NO_PARTIAL: rt::Const<[i8; 55]> =
    rt::Const::new(rt::chars(b"Argument to with() must contain some date/time fields."));

/// Helper function to split the string into its two constituent encodings
/// and call two different functions depending on the encoding
pub unsafe fn handle_string_encodings<T: Copy>(
    ret: *mut result<T, TemporalError>,
    isolate: *mut Isolate,
    mut string: DirectHandle<String>,
    utf8_fn: *mut function_5<
        *mut result<T, TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<i8, CharTraitsI8>,
    >,
    utf16_fn: *mut function_5<
        *mut result<T, TemporalError>,
        *const __policy_storage,
        *mut basic_string_view<u16, CharTraitsU16>,
    >,
) {
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let no_gc = PerThreadAssertScopeEmpty::<false>::new();
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
    if FlatContent::is_one_byte(&raw const flat) {
        let content = FlatContent::to_one_byte_vector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = basic_string_view::<i8, CharTraitsI8>::with_s(content.data() as *const i8, content.size());
        function_5::<*mut result<T, TemporalError>, *const __policy_storage, *mut basic_string_view<i8, CharTraitsI8>>::call_2(ret, utf8_fn, view);
    } else {
        let content = FlatContent::to_uc16_vector(&raw const flat);
        let view = basic_string_view::<u16, CharTraitsU16>::with_s(content.data(), content.size());
        function_5::<*mut result<T, TemporalError>, *const __policy_storage, *mut basic_string_view<u16, CharTraitsU16>>::call_2(ret, utf16_fn, view);
    }
}

/// Take a Rust Result and turn it into a Maybe, suitable for use
/// with error handling macros.
///
/// Note that a lot of the types returned by Rust code prefer
/// move semantics, try using MOVE_RETURN_ON_EXCEPTION
pub unsafe fn extract_rust_result<ContainedValue: Copy, T: Copy>(
    isolate: *mut Isolate,
    rust_result: *mut result<ContainedValue, TemporalError, variant_2<Ok<ContainedValue>, Err<TemporalError>, T>>,
) -> Maybe<ContainedValue>
where
    AccessUnion: GetAlt_5<T, 1, Err<TemporalError>, T> + GetAlt_4<T, 0, Ok<ContainedValue>, T>,
    Maybe<ContainedValue>: New,
    optional<ContainedValue>: modules_fuzztest::New<nullopt_t, false, (), (), (), false>,
{
    if result::<ContainedValue, TemporalError, variant_2<Ok<ContainedValue>, Err<TemporalError>, T>>::is_err(
        rust_result,
    ) {
        let mut err = *optional::<TemporalError>::value_mut_4(&mut result::<
            ContainedValue,
            TemporalError,
            variant_2<Ok<ContainedValue>, Err<TemporalError>, T>,
        >::err::<
            __impl<
                Ok<ContainedValue>,
                Err<TemporalError>,
                CopyAssignmentTriviallyAvailable<
                    __traits_3<Ok<ContainedValue>, Err<TemporalError>>,
                    __base_2<0, Ok<ContainedValue>, Err<TemporalError>, T>,
                >,
            >,
            T,
            0,
        >(rust_result));
        let mut msg = Handle::<String>::new();
        if OptionalStorageBaseStringView::has_value_3(&raw const err.msg.base.base.base.base.base) {
            let success = Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                *OptionalStringView::value_mut_2(&raw mut err.msg),
                AllocationType::Young,
            )
            .to_handle(&raw mut msg);
            if !success {
                msg = Factory::new_string_from_static_chars::<13>(
                    Isolate::factory(isolate),
                    rt::literal(b"(utf8 error)\0"),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::new_string_from_static_chars::<19>(
                Isolate::factory(isolate),
                rt::literal(b"Unspecified error.\0"),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
            TemporalRsErrorKind::RANGE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
            TemporalRsErrorKind::SYNTAX => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_syntax_error_with_args_string_handle(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::TemporalWithArg,
                            Factory::new_string_from_static_chars::<16>(
                                Isolate::factory(isolate),
                                rt::literal(b"Internal error:\0"),
                                AllocationType::Young,
                            ),
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
        }
    }
    just_move::<ContainedValue>(*optional::<ContainedValue>::value_mut_3(&mut result::<
        ContainedValue,
        TemporalError,
        variant_2<Ok<ContainedValue>, Err<TemporalError>, T>,
    >::ok_2(rust_result)))
}

pub unsafe fn extract_rust_result_string(
    ret: *mut Maybe<basic_string<i8>>,
    isolate: *mut Isolate,
    rust_result: *mut ResultString,
) {
    if ResultString::is_err(rust_result) {
        let mut err = *optional::<TemporalError>::value_mut_4(&mut ResultString::err::<ImplString, UnionStringOk, 1>(
            rust_result,
        ));
        let mut msg = Handle::<String>::new();
        if OptionalStorageBaseStringView::has_value_3(&raw const err.msg.base.base.base.base.base) {
            let success = Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                *OptionalStringView::value_mut_2(&raw mut err.msg),
                AllocationType::Young,
            )
            .to_handle(&raw mut msg);
            if !success {
                msg = Factory::new_string_from_static_chars::<13>(
                    Isolate::factory(isolate),
                    rt::literal(b"(utf8 error)\0"),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::new_string_from_static_chars::<19>(
                Isolate::factory(isolate),
                rt::literal(b"Unspecified error.\0"),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
                return;
            }
            TemporalRsErrorKind::RANGE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
                return;
            }
            TemporalRsErrorKind::SYNTAX => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_syntax_error_with_args_string_handle(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
                return;
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::TemporalWithArg,
                            Factory::new_string_from_static_chars::<16>(
                                Isolate::factory(isolate),
                                rt::literal(b"Internal error:\0"),
                                AllocationType::Young,
                            ),
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
                return;
            }
        }
    }
    {
        rt::temp!(t, OptionalStringBasicString);
        ResultString::ok::<ImplString, UnionStringOk, 1>(t.p(), rust_result);
        just_move_2::<basic_string<i8>>(ret, OptionalStringBasicString::value_mut_5(t.live()));
    }
}

pub unsafe fn extract_rust_result_unique_ptr<T: Copy>(
    isolate: *mut Isolate,
    rust_result: *mut result<unique_ptr<T, default_delete<T>>, TemporalError>,
) -> Maybe<unique_ptr<T, default_delete<T>>>
where
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
{
    if <result<unique_ptr<T, default_delete<T>>, TemporalError>>::is_err(rust_result) {
        let mut err = *optional::<TemporalError>::value_mut_4(&mut <result<
            unique_ptr<T, default_delete<T>>,
            TemporalError,
        >>::err::<(), (), 0>(rust_result));
        let mut msg = Handle::<String>::new();
        if OptionalStorageBaseStringView::has_value_3(&raw const err.msg.base.base.base.base.base) {
            let success = Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                *OptionalStringView::value_mut_2(&raw mut err.msg),
                AllocationType::Young,
            )
            .to_handle(&raw mut msg);
            if !success {
                msg = Factory::new_string_from_static_chars::<13>(
                    Isolate::factory(isolate),
                    rt::literal(b"(utf8 error)\0"),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::new_string_from_static_chars::<19>(
                Isolate::factory(isolate),
                rt::literal(b"Unspecified error.\0"),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
            }
            TemporalRsErrorKind::RANGE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
            }
            TemporalRsErrorKind::SYNTAX => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_syntax_error_with_args_string_handle(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::TemporalWithArg,
                            Factory::new_string_from_static_chars::<16>(
                                Isolate::factory(isolate),
                                rt::literal(b"Internal error:\0"),
                                AllocationType::Young,
                            ),
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
            }
        }
    }
    {
        rt::temp!(
            t,
            optional_2<
                unique_ptr<T, default_delete<T>>,
                __optional_move_base<
                    unique_ptr<T, default_delete<T>>,
                    __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
                >,
            >
        );
        <result<unique_ptr<T, default_delete<T>>, TemporalError>>::ok::<(), (), 0>(t.p(), rust_result);
        just_move_3::<unique_ptr<T, default_delete<T>>>(optional_2::<
            unique_ptr<T, default_delete<T>>,
            __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        >::value_mut_5(t.live()))
    }
}

pub unsafe fn extract_rust_result_owned_relative_to(
    isolate: *mut Isolate,
    rust_result: *mut result<OwnedRelativeTo, TemporalError>,
) -> Maybe<OwnedRelativeTo> {
    if <result<OwnedRelativeTo, TemporalError>>::is_err(rust_result) {
        let mut err =
            *optional::<TemporalError>::value_mut_4(&mut <result<OwnedRelativeTo, TemporalError>>::err::<(), (), 0>(
                rust_result,
            ));
        let mut msg = Handle::<String>::new();
        if OptionalStorageBaseStringView::has_value_3(&raw const err.msg.base.base.base.base.base) {
            let success = Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                *OptionalStringView::value_mut_2(&raw mut err.msg),
                AllocationType::Young,
            )
            .to_handle(&raw mut msg);
            if !success {
                msg = Factory::new_string_from_static_chars::<13>(
                    Isolate::factory(isolate),
                    rt::literal(b"(utf8 error)\0"),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::new_string_from_static_chars::<19>(
                Isolate::factory(isolate),
                rt::literal(b"Unspecified error.\0"),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<OwnedRelativeTo>::from_null_maybe_type(NULL_MAYBE);
            }
            TemporalRsErrorKind::RANGE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<OwnedRelativeTo>::from_null_maybe_type(NULL_MAYBE);
            }
            TemporalRsErrorKind::SYNTAX => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_syntax_error_with_args_string_handle(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<OwnedRelativeTo>::from_null_maybe_type(NULL_MAYBE);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::TemporalWithArg,
                            Factory::new_string_from_static_chars::<16>(
                                Isolate::factory(isolate),
                                rt::literal(b"Internal error:\0"),
                                AllocationType::Young,
                            ),
                            msg,
                        )
                        .deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return Maybe::<OwnedRelativeTo>::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }
    {
        rt::temp!(t, optional_2<OwnedRelativeTo, OptionalMoveBaseOwnedRelativeTo>);
        <result<OwnedRelativeTo, TemporalError>>::ok::<(), (), 0>(t.p(), rust_result);
        just_move_3::<OwnedRelativeTo>(optional_2::<OwnedRelativeTo, OptionalMoveBaseOwnedRelativeTo>::value_mut_5(
            t.live(),
        ))
    }
}

pub unsafe fn extract_rust_result_time_zone(
    isolate: *mut Isolate,
    rust_result: *mut ResultTimeZone,
) -> Maybe<TimeZone> {
    if ResultTimeZone::is_err(rust_result) {
        let mut err = *optional::<TemporalError>::value_mut_4(
            &mut ResultTimeZone::err::<ImplTimeZone, UnionTimeZone, 0>(rust_result),
        );
        let mut msg = Handle::<String>::new();
        if OptionalStorageBaseStringView::has_value_3(&raw const err.msg.base.base.base.base.base) {
            let success = Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                *OptionalStringView::value_mut_2(&raw mut err.msg),
                AllocationType::Young,
            )
            .to_handle(&raw mut msg);
            if !success {
                msg = Factory::new_string_from_static_chars::<13>(
                    Isolate::factory(isolate),
                    rt::literal(b"(utf8 error)\0"),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = Factory::new_string_from_static_chars::<19>(
                Isolate::factory(isolate),
                rt::literal(b"Unspecified error.\0"),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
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
            TemporalRsErrorKind::RANGE => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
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
            TemporalRsErrorKind::SYNTAX => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_syntax_error_with_args_string_handle(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            msg,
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
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::TemporalWithArg,
                            Factory::new_string_from_static_chars::<16>(
                                Isolate::factory(isolate),
                                rt::literal(b"Internal error:\0"),
                                AllocationType::Young,
                            ),
                            msg,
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
    }
    just_move_4::<TimeZone>(optional::<TimeZone>::value_mut_4(&mut ResultTimeZone::ok_time_zone(rust_result)))
}

/// Helper function to construct a js_type that wraps a RustType (infallible)
pub unsafe fn construct_rust_wrapping_type_js_function<T: Copy, JSType: Copy>(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: *mut unique_ptr<T, default_delete<T>>,
) -> MaybeDirectHandle<JSType>
where
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
    JSType: InitializeWithWrappedRustValue<T>,
{
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<T>, rust_shared = <shared_ptr<T>>::from_unique_ptr(rust_value));
    let managed = DirectHandle::<CppGCManaged<T>>::from_handle(<CppGCManaged<T> as Create<T>>::create(
        isolate,
        0,
        <shared_ptr<T>>::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver =
        cast::<DirectHandle<HeapObject>, DirectHandle<JSReceiver>, JSReceiver, HeapObject>(new_target);
    let mut map = DirectHandle::<Map>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle(&raw mut map) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = DirectHandle::<JSType>::from_handle(cast::<Handle<JSObject>, Handle<JSType>, JSType, JSObject>(
        Factory::new_fast_or_slow_js_object_from_map(Isolate::factory(isolate), map),
    ));
    <JSType as InitializeWithWrappedRustValue<T>>::initialize_with_wrapped_rust_value(
        object.arrow().arrow().arrow(),
        managed.deref(),
    );
    MaybeDirectHandle::from_direct_handle(object)
}

/// Helper function to construct a js_type that wraps a RustType (fallible)
pub unsafe fn construct_rust_wrapping_type_js_function_result<T: Copy, JSType: Copy>(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: *mut result<unique_ptr<T, default_delete<T>>, TemporalError>,
) -> MaybeDirectHandle<JSType>
where
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    T: OperatorDelete,
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
    JSType: InitializeWithWrappedRustValue<T>,
{
    rt::scoped!(unique_ptr<T, default_delete<T>>, rust_value = unique_ptr::<T, default_delete<T>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()));
    if !Maybe::<unique_ptr<T, default_delete<T>>>::move_to_unique_ptr_ptr(
        &mut rt::scoped(extract_rust_result_unique_ptr::<T>(isolate, rust_result)).0,
        &raw mut rust_value,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    construct_rust_wrapping_type_js_function::<T, JSType>(isolate, target, new_target, &raw mut rust_value)
}

/// Most of the time you just need js_type's constructor as the target,
/// these helpers let you skip passing the argument
pub unsafe fn construct_rust_wrapping_type<T: Copy, JSType: Copy>(
    isolate: *mut Isolate,
    rust_value: *mut unique_ptr<T, default_delete<T>>,
) -> MaybeDirectHandle<JSType>
where
    JSType: GetConstructorTarget + InitializeWithWrappedRustValue<T>,
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
{
    let ctor = <JSType as GetConstructorTarget>::get_constructor_target(isolate);
    construct_rust_wrapping_type_js_function::<T, JSType>(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::from_direct_handle_js_function(ctor),
        rust_value,
    )
}

pub unsafe fn construct_rust_wrapping_type_result<T: Copy, JSType: Copy>(
    isolate: *mut Isolate,
    rust_result: *mut result<unique_ptr<T, default_delete<T>>, TemporalError>,
) -> MaybeDirectHandle<JSType>
where
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    JSType: GetConstructorTarget + InitializeWithWrappedRustValue<T>,
    T: OperatorDelete,
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
{
    let ctor = <JSType as GetConstructorTarget>::get_constructor_target(isolate);
    construct_rust_wrapping_type_js_function_result::<T, JSType>(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::from_direct_handle_js_function(ctor),
        rust_result,
    )
}

pub trait CastIntegralDouble<IntegerType>: Sized {
    unsafe fn cast_integral_double(d: f64) -> IntegerType;
}

// ====== Numeric conversions ======

/// Note: All of these IntegralDouble functions MUST
/// be given an integral number, typically obtained via
/// to_integer_if_integral or to_integer_with_truncation.
pub unsafe fn cast_integral_double_i32(d: f64) -> i32 { rt::f64_to_i32(d) }

pub unsafe fn cast_integral_double_i8(d: f64) -> i8 { rt::f64_to_i8(d) }

pub unsafe fn cast_integral_double_u8(d: f64) -> u8 { rt::f64_to_u8(d) }

pub unsafe fn cast_integral_double_u16(d: f64) -> u16 { rt::f64_to_u16(d) }

impl CastIntegralDouble<i32> for f64 {
    #[inline(always)]
    unsafe fn cast_integral_double(d: Self) -> i32 { cast_integral_double_i32(d) }
}

impl CastIntegralDouble<u8> for f64 {
    #[inline(always)]
    unsafe fn cast_integral_double(d: Self) -> u8 { cast_integral_double_u8(d) }
}

pub unsafe fn clamp_integral_double_i32(d: f64, min: i32, max: i32) -> i32 {
    let clamped = *clamp::<f64>(&raw const d, &(min as f64), &(max as f64));
    cast_integral_double_i32(clamped)
}

pub unsafe fn clamp_integral_double_i8(d: f64, min: i8, max: i8) -> i8 {
    let clamped = *clamp::<f64>(&raw const d, &(min as f64), &(max as f64));
    cast_integral_double_i8(clamped)
}

pub unsafe fn clamp_integral_double_u8(d: f64, min: u8, max: u8) -> u8 {
    let clamped = *clamp::<f64>(&raw const d, &(min as f64), &(max as f64));
    cast_integral_double_u8(clamped)
}

pub unsafe fn clamp_integral_double_u16(d: f64, min: u16, max: u16) -> u16 {
    let clamped = *clamp::<f64>(&raw const d, &(min as f64), &(max as f64));
    cast_integral_double_u16(clamped)
}

pub unsafe fn clamp_integral_double_to_range_i32(d: f64) -> i32 { clamp_integral_double_i32(d, i32::MIN, i32::MAX) }

pub unsafe fn clamp_integral_double_to_range_i8(d: f64) -> i8 { clamp_integral_double_i8(d, i8::MIN, i8::MAX) }

pub unsafe fn check_double_in_range<IntegerType: Copy, T: Copy>(isolate: *mut Isolate, d: f64) -> Maybe<IntegerType>
where
    T: Check<f64>,
    Maybe<IntegerType>: New_2,
    f64: CastIntegralDouble<IntegerType>,
{
    if !is_value_in_range_for_numeric_type::<f64, { IS_SUPPORTED }, IsValueInRangeFastOp<IntegerType, f64>, 0, T>(d) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<22>(
                        Isolate::factory(isolate),
                        INTEGER_OUT_OF_RANGE.p(),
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
        return <Maybe<IntegerType> as New_2>::new(NULL_MAYBE);
    }
    just_move::<IntegerType>(<f64 as CastIntegralDouble<IntegerType>>::cast_integral_double(d))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tointegerifintegral
pub unsafe fn to_integer_if_integral(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandleHeapNumber::new();
    if !Object::to_number_object_direct_handle(isolate, argument).to(&raw mut number) {
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    let number_double = Object::number_value(number.deref_3());
    // 2. If number is not an integral Number, throw a RangeError exception.
    if !isfinite_f64(number_double) || rt::math::nearbyint(number_double) != number_double {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<25>(
                        Isolate::factory(isolate),
                        FINITE_INTEGER.p(),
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
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 3. Return ℝ(number).
    just::<f64>(number_double)
}

/// temporal_rs currently accepts integer types in cases where
/// the spec uses a double (and bounds-checks later). This helper
/// allows safely converting objects to some known integer type.
///
/// TODO(manishearth) This helper should be removed when it is unnecessary.
/// Tracked in https://github.com/boa-dev/temporal/issues/334
pub unsafe fn to_integer_type_if_integral(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<isize> {
    let mut d = 0.0f64;
    if !Maybe::<f64>::to(&to_integer_if_integral(isolate, argument), &raw mut d) {
        return Maybe::<isize>::from_null_maybe_type_isize(NULL_MAYBE);
    }
    if !is_value_in_range_for_numeric_type::<
        f64,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<isize, f64>,
        0,
        DstRangeRelationToSrcRangeImpl<isize, f64>,
    >(d)
    {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<22>(
                        Isolate::factory(isolate),
                        INTEGER_OUT_OF_RANGE.p(),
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
        return Maybe::<isize>::from_null_maybe_type_isize(NULL_MAYBE);
    }
    just_move::<isize>(rt::f64_to_isize(d))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tointegerwithtruncation
pub unsafe fn to_integer_with_truncation(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandleHeapNumber::new();
    if !Object::to_number_object_direct_handle(isolate, argument).to(&raw mut number) {
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    let number_double = Object::number_value(number.deref_3());
    // 2. If number is NaN, +∞𝔽 or -∞𝔽, throw a RangeError exception.
    if !isfinite_f64(number_double) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<25>(
                        Isolate::factory(isolate),
                        FINITE_INTEGER.p(),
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
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 3. Return truncate(number).
    just_move::<f64>(rt::math::trunc(number_double))
}

pub unsafe fn to_integer_with_truncation_plain(p0: *mut Isolate, p1: usize) -> Maybe<f64> {
    to_integer_with_truncation(p0, rt::same_bytes(p1))
}

/// Same as to_integer_with_truncation, but returns 0 when undefined
pub unsafe fn to_integer_with_truncation_or_zero(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    if is_undefined_object(argument.deref_object()) {
        return just_move::<f64>(0.0);
    }
    to_integer_with_truncation(isolate, argument)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-topositiveintegerwithtruncation
pub unsafe fn to_positive_integer_with_truncation(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let integer be ?ToIntegerWithTruncation(argument).
    let mut integer = 0.0f64;
    if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, argument), &raw mut integer) {
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 2. If integer is ≤ 0, throw a RangeError exception
    if integer <= 0.0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<27>(
                        Isolate::factory(isolate),
                        rt::literal(b"Expected positive integer.\0"),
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
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 3. Return integer.
    just::<f64>(integer)
}

pub unsafe fn to_positive_integer_with_truncation_plain(p0: *mut Isolate, p1: usize) -> Maybe<f64> {
    to_positive_integer_with_truncation(p0, rt::same_bytes(p1))
}

pub const U64_HIGH_BIT_MASK: usize = 1 << 63;

/// Throws RangeErrors for out-of-range BigInts, checking IsValidEpochNanoseconds
pub unsafe fn get_i128_from_bigint(isolate: *mut Isolate, bigint: DirectHandle<BigInt>) -> Maybe<I128Nanoseconds> {
    if BigInt::words64_count(bigint.arrow().arrow().arrow()) > 2 {
        // 3. ! IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // range_error exception.
        //
        // This only performs part of the check, the rest of it is done below with
        // is_valid()
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<26>(
                        Isolate::factory(isolate),
                        NS_OUT_OF_RANGE.p(),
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
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    let mut words: [usize; 2] = [0, 0];
    let mut word_count: u32 = 2;
    let mut sign_bit: i32 = 0;
    BigInt::to_words_array64(
        bigint.arrow().arrow().arrow(),
        &raw mut sign_bit,
        &raw mut word_count,
        &raw mut words as *mut usize,
    );
    if (words[1] & U64_HIGH_BIT_MASK) != 0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<26>(
                        Isolate::factory(isolate),
                        NS_OUT_OF_RANGE.p(),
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
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    let mut high = words[1];
    if sign_bit == 1 {
        high |= U64_HIGH_BIT_MASK;
    }
    let mut ns = rt::room!(I128Nanoseconds);
    ns.high = high;
    ns.low = words[0];
    if !ns.is_valid() {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<26>(
                        Isolate::factory(isolate),
                        NS_OUT_OF_RANGE.p(),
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
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    just::<I128Nanoseconds>(ns)
}

pub static NS_OUT_OF_RANGE: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"Nanoseconds out of range."));

pub unsafe fn i128_to_bigint(isolate: *mut Isolate, ns: I128Nanoseconds) -> MaybeDirectHandle<BigInt> {
    let mut words = rt::room!([usize; 2]);
    let sign_bit: bool;
    if (ns.high & U64_HIGH_BIT_MASK) != 0 {
        sign_bit = true;
        words[1] = ns.high & !U64_HIGH_BIT_MASK;
    } else {
        sign_bit = false;
        words[1] = ns.high;
    }
    words[0] = ns.low;
    BigInt::from_words64(isolate, sign_bit as i32, 2, &raw mut words as *const usize)
}

pub unsafe fn is_valid_time(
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
pub unsafe fn iso_days_in_month(year: i32, month: u8) -> i8 {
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
pub unsafe fn is_valid_iso_date(year: f64, month: f64, day: f64) -> bool {
    // 1. If month < 1 or month > 12, then
    if month < 1.0 || month > 12.0 {
        // a. Return false.
        return false;
    }
    // This check is technically needed later when we check if things are in the
    // Temporal range, but we do it now to ensure we can safely cast to int32_t
    // before passing to Rust See https://github.com/boa-dev/temporal/issues/334.
    if !is_value_in_range_for_numeric_type::<
        f64,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<i32, f64>,
        0,
        DstRangeRelationToSrcRangeImpl<i32, f64>,
    >(year)
    {
        return false;
    }
    // is_valid_iso_date does not care about years that are "out of Temporal range",
    // that gets handled later.
    let year_int: i32 = rt::f64_to_i32(year);
    let month_int: u8 = rt::f64_to_u8(month);
    // 2. Let daysInMonth be ISODaysInMonth(year, month).
    // 3. If day < 1 or day > daysInMonth, then
    if day < 1.0 || day > iso_days_in_month(year_int, month_int) as i32 as f64 {
        // a. Return false.
        return false;
    }
    // 4. Return true.
    true
}

pub unsafe fn to_month_code_plain(p0: *mut Maybe<basic_string<i8>>, p1: *mut Isolate, p2: usize) {
    to_month_code(p0, p1, rt::same_bytes(p2))
}

// ====== Options getters ======

/// https://tc39.es/proposal-temporal/#sec-temporal-tomonthcode
pub unsafe fn to_month_code(ret: *mut Maybe<basic_string<i8>>, isolate: *mut Isolate, argument: DirectHandle<Object>) {
    // 1. Let monthCode be ?ToPrimitive(argument, string).
    let mut mc_prim = DirectHandle::<Object>::new();
    if is_js_receiver(argument.deref_object()) {
        if !JSReceiver::to_primitive_direct_handle(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(argument),
            ToPrimitiveHint::String,
        )
        .to(&raw mut mc_prim)
        {
            Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
    } else {
        mc_prim = argument;
    }
    // 2. If monthCode is not a String, throw a TypeError exception.
    if !is_string(mc_prim.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<25>(
                        Isolate::factory(isolate),
                        MONTH_CODE_OUT_OF_RANGE.p(),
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
        Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
        return;
    }
    rt::object!(
        basic_string<i8>,
        month_code =
            String::to_std_string(cast::<TaggedObject, Tagged<String>, String, Object>(mc_prim.deref_object()).arrow())
    );
    // 3. If the length of monthCode is not 3 or 4, throw a RangeError exception.
    if <basic_string<i8>>::size(month_code) != 3 && <basic_string<i8>>::size(month_code) != 4 {
        throw_new_error_2!(isolate, ret);
    }
    // 4. If the first code unit of monthCode is not 0x004D (LATIN CAPITAL LETTER
    // M), throw a range_error exception.
    if *<basic_string<i8>>::index_mut(month_code, 0) as u8 != b'M' {
        throw_new_error_2!(isolate, ret);
    }
    // 5. If the second code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a range_error
    // exception.
    if *<basic_string<i8>>::index_mut(month_code, 1) < b'0' as i8
        || *<basic_string<i8>>::index_mut(month_code, 1) > b'9' as i8
    {
        throw_new_error_2!(isolate, ret);
    }
    // 6. If the third code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a range_error
    // exception.
    if *<basic_string<i8>>::index_mut(month_code, 2) < b'0' as i8
        || *<basic_string<i8>>::index_mut(month_code, 2) > b'9' as i8
    {
        throw_new_error_2!(isolate, ret);
    }
    // 7. If the length of monthCode is 4 and the fourth code unit of monthCode is
    // not 0x004C (LATIN CAPITAL LETTER L), throw a range_error exception.
    if <basic_string<i8>>::size(month_code) == 4 && *<basic_string<i8>>::index_mut(month_code, 3) as u8 != b'L' {
        throw_new_error_2!(isolate, ret);
    }
    // 8. Let monthCodeDigits be the substring of monthCode from 1 to 3.
    // 9. Let monthCodeInteger be ℝ(StringToNumber(monthCodeDigits)).
    // 10. If monthCodeInteger is 0 and the length of monthCode is not 4, throw a
    // range_error exception.
    if *<basic_string<i8>>::index_mut(month_code, 1) as u8 == b'0'
        && *<basic_string<i8>>::index_mut(month_code, 2) as u8 == b'0'
        && <basic_string<i8>>::size(month_code) != 4
    {
        throw_new_error_2!(isolate, ret);
    }
    // 11. Return monthCode.
    just_2::<basic_string<i8>>(ret, month_code);
}

pub static MONTH_CODE_OUT_OF_RANGE: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"Month code out of range."));

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaloverflow
/// Also handles the undefined check from get_options_object
pub unsafe fn to_temporal_overflow_handle_undefined(
    isolate: *mut Isolate,
    maybe_options: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<ArithmeticOverflow> {
    let mut options = DirectHandle::<Object>::new();
    // Default is "constrain"
    if !maybe_options.to_handle(&raw mut options) || is_undefined_object(options.deref_object()) {
        return just_move::<ArithmeticOverflow>(ArithmeticOverflow::from_arithmetic_overflow_value(
            ArithmeticOverflow::CONSTRAIN,
        ));
    }
    let overflow_ident =
        FactoryBase::<Factory>::overflow_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_internalized_string_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TemporalWithArg,
                    Factory::new_string_from_static_chars::<23>(
                        Isolate::factory(isolate),
                        OPTION_MUST_BE_OBJECT.p(),
                        AllocationType::Young,
                    ),
                    overflow_ident,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<ArithmeticOverflow>::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. Return ? GetOption(options, "overflow", « String », « "constrain",
    // "reject" », "constrain").
    get_string_option_string_view::<ArithmeticOverflow>(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(options),
        DirectHandle::<String>::from_handle_internalized_string(overflow_ident),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
            *const [basic_string_view<i8, CharTraitsI8>; 2],
            basic_string_view<i8, CharTraitsI8>,
        >(&[
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"constrain".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"reject".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<ArithmeticOverflow, *const ArithmeticOverflow>::from_array_arr::<2>(&to_array_2::<
            *mut [ArithmeticOverflow; 2],
            ArithmeticOverflow,
        >(&mut [
            ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN),
            ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::REJECT),
        ])),
        optional::<ArithmeticOverflow>::from_v_4(ArithmeticOverflow::CONSTRAIN),
    )
}

// https://tc39.es/proposal-temporal/#sec-temporal-getdirectionoption

pub unsafe fn get_direction_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<TransitionDirection> {
    // 1. Let stringValue be ? GetOption(options, "direction", string, « "next",
    // "previous" », required).
    let mut dir = TransitionDirection::new();
    if !Maybe::<TransitionDirection>::to(
        &get_string_option_string_view::<TransitionDirection>(
            isolate,
            cast::<DirectHandle<JSReceiver>, DirectHandle<JSReceiver>, JSReceiver, JSReceiver>(options),
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::direction_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            ),
            method_name,
            SpanStringViewBasicStringViewConst::from_array_arr::<2>(&to_array_2::<
                *const [basic_string_view<i8, CharTraitsI8>; 2],
                basic_string_view<i8, CharTraitsI8>,
            >(&[
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"next".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"previous".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            ])),
            span::<TransitionDirection, *const TransitionDirection>::from_array_arr::<2>(&to_array_2::<
                *mut [TransitionDirection; 2],
                TransitionDirection,
            >(&mut [
                TransitionDirection::from_transition_direction_value(TransitionDirection::NEXT),
                TransitionDirection::from_transition_direction_value(TransitionDirection::PREVIOUS),
            ])),
            optional::<TransitionDirection>::from_nullopt_t(NULLOPT),
        ),
        &raw mut dir,
    ) {
        return Maybe::<TransitionDirection>::from_null_maybe_type(NULL_MAYBE);
    }
    just::<TransitionDirection>(dir)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaldisambiguationoption
/// Also handles the undefined check from get_options_object
pub unsafe fn get_temporal_disambiguation_option_handle_undefined(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<Disambiguation> {
    // Default is "compatible"
    if is_undefined_object(options.deref_object()) {
        return just_move::<Disambiguation>(Disambiguation::from_disambiguation_value(Disambiguation::COMPATIBLE));
    }
    let disambiguation_ident = FactoryBase::<Factory>::disambiguation_string::<Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>
    );
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_internalized_string_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TemporalWithArg,
                    Factory::new_string_from_static_chars::<23>(
                        Isolate::factory(isolate),
                        OPTION_MUST_BE_OBJECT.p(),
                        AllocationType::Young,
                    ),
                    disambiguation_ident,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<Disambiguation>::from_null_maybe_type(NULL_MAYBE);
    }
    // 1. Let stringValue be ?GetOption(options, "disambiguation", string, «
    // "compatible", "earlier", "later", "reject" », "compatible").
    get_string_option_string_view::<Disambiguation>(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(options),
        DirectHandle::<String>::from_handle_internalized_string(disambiguation_ident),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
            *const [basic_string_view<i8, CharTraitsI8>; 4],
            basic_string_view<i8, CharTraitsI8>,
        >(&[
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"compatible".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"earlier".as_ptr(),
                __size: 7,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"later".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"reject".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<Disambiguation, *const Disambiguation>::from_array_arr::<4>(&to_array_4::<
            *mut [Disambiguation; 4],
            Disambiguation,
        >(&mut [
            Disambiguation::from_disambiguation_value(Disambiguation::COMPATIBLE),
            Disambiguation::from_disambiguation_value(Disambiguation::EARLIER),
            Disambiguation::from_disambiguation_value(Disambiguation::LATER),
            Disambiguation::from_disambiguation_value(Disambiguation::REJECT),
        ])),
        optional::<Disambiguation>::from_v_4(Disambiguation::COMPATIBLE),
    )
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaloffsetoption
/// Also handles the undefined check from get_options_object
pub unsafe fn get_temporal_offset_option_handle_undefined(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
    fallback: OffsetDisambiguation,
    method_name: *const i8,
) -> Maybe<OffsetDisambiguation> {
    // Default is fallback
    if is_undefined_object(options.deref_object()) {
        return just::<OffsetDisambiguation>(fallback);
    }
    let offset_ident =
        FactoryBase::<Factory>::offset_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_internalized_string_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TemporalWithArg,
                    Factory::new_string_from_static_chars::<23>(
                        Isolate::factory(isolate),
                        OPTION_MUST_BE_OBJECT.p(),
                        AllocationType::Young,
                    ),
                    offset_ident,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<OffsetDisambiguation>::from_null_maybe_type(NULL_MAYBE);
    }
    // 5. Let stringValue be ? GetOption(options, "offset", string, « "prefer",
    // "use", "ignore", "reject" », stringFallback).
    get_string_option_string_view::<OffsetDisambiguation>(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(options),
        DirectHandle::<String>::from_handle_internalized_string(offset_ident),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
            *const [basic_string_view<i8, CharTraitsI8>; 4],
            basic_string_view<i8, CharTraitsI8>,
        >(&[
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"prefer".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> { __data: c"use".as_ptr(), __size: 3, _of: std::marker::PhantomData },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ignore".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"reject".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<OffsetDisambiguation, *const OffsetDisambiguation>::from_array_arr::<4>(&to_array_4::<
            *mut [OffsetDisambiguation; 4],
            OffsetDisambiguation,
        >(&mut [
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::PREFER),
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::USE),
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::IGNORE),
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::REJECT),
        ])),
        optional::<OffsetDisambiguation>::from_v_ref(fallback),
    )
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalfractionalseconddigitsoption
pub unsafe fn get_temporal_fractional_second_digits_option(
    isolate: *mut Isolate,
    normalized_options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<Precision> {
    let auto_val = Precision { is_minute: false, precision: optional::<u8>::from_nullopt_t_nullopt_t(NULLOPT) };
    let factory = Isolate::factory(isolate);
    // 1. Let digitsValue be ?Get(options, "fractionalSecondDigits").
    let mut digits_val = DirectHandle::<Object>::new();
    if !JSReceiver::get_property(
        isolate,
        normalized_options,
        DirectHandle::<Name>::from_handle_internalized_string(
            FactoryBase::<Factory>::fractional_second_digits_string::<Isolate>(factory as *mut FactoryBase<Factory>),
        ),
    )
    .to_direct_handle(&raw mut digits_val)
    {
        return Maybe::<Precision>::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If digitsValue is undefined, return auto.
    if is_undefined_object(digits_val.deref_object()) {
        return just::<Precision>(auto_val);
    }
    // 3. If digitsValue is not a Number, then
    if !is_number(digits_val.deref_object()) {
        let mut string = DirectHandle::<String>::new();
        if !Object::to_string_object_direct_handle(isolate, digits_val).to(&raw mut string) {
            return Maybe::<Precision>::from_null_maybe_type(NULL_MAYBE);
        }
        //  a. If ? ToString(digitsValue) is not "auto", throw a RangeError
        //  exception.
        if !String::equals_isolate(
            isolate,
            string,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::auto_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_internalized_string(
                        Isolate::factory(isolate),
                        MessageTemplate::PropertyValueOutOfRange,
                        FactoryBase::<Factory>::fractional_second_digits_string::<Isolate>(
                            factory as *mut FactoryBase<Factory>,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return Maybe::<Precision>::from_null_maybe_type(NULL_MAYBE);
        }
        //  b. Return auto.
        return just::<Precision>(auto_val);
    }
    // 4. If digitsValue is NaN, +∞𝔽, or -∞𝔽, throw a RangeError exception.
    let digits_num = cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(digits_val.deref_object());
    let digits_float = Object::number_value(digits_num);
    if isnan_f64(digits_float) || isinf_f64(digits_float) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::PropertyValueOutOfRange,
                    FactoryBase::<Factory>::fractional_second_digits_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<Precision>::from_null_maybe_type(NULL_MAYBE);
    }
    // 5. Let digitCount be floor(ℝ(digitsValue)).
    let digit_count: f64 = rt::math::floor(digits_float);
    // 6. If digitCount < 0 or digitCount > 9, throw a RangeError exception.
    if digit_count < 0.0 || digit_count > 9.0 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_internalized_string(
                    Isolate::factory(isolate),
                    MessageTemplate::PropertyValueOutOfRange,
                    FactoryBase::<Factory>::fractional_second_digits_string::<Isolate>(
                        factory as *mut FactoryBase<Factory>,
                    ),
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<Precision>::from_null_maybe_type(NULL_MAYBE);
    }
    let clamped = cast_integral_double_u8(digit_count);
    just_move::<Precision>(Precision { is_minute: false, precision: optional::<u8>::from_v_ref(clamped) })
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalunitvaluedoption
pub unsafe fn get_temporal_unit_valued_option(
    isolate: *mut Isolate,
    normalized_options: DirectHandle<JSReceiver>,
    key: DirectHandle<String>,
    default_value: DefaultValue,
    method_name: *const i8,
) -> Maybe<optional<Unit>> {
    // 1. Let allowedStrings be a List containing all values in the "Singular
    // property name" and "Plural property name" columns of Table 21, except the
    // header row.
    // 2. Append "auto" to allowedStrings.
    // 3. NOTE: For each singular Temporal unit name that is contained within
    // allowedStrings, the corresponding plural name is also contained within it.

    // 4. If default is unset, then
    // a. Let defaultValue be undefined.

    let mut wrapped_default = optional::<optional<Unit>>::from_nullopt_t(NULLOPT);
    if matches!(default_value, DefaultValue::Unset) {
        // get_string_option treats a null default as REQUIRED
        // however, we also wish to handle undefined/UNSET here, which we
        // represent as a None value in the inner optional
        wrapped_default = make_optional::<optional<Unit>>(optional::<Unit>::from_nullopt_t(NULLOPT));
    }
    // 6. Let value be ? GetOption(options, key, string, allowedStrings,
    // defaultValue).

    let mut value = optional::<u32>::new_2();
    if !Maybe::<optional<u32>>::to_optional_ptr(
        &get_string_option_string_view_unit_value(
            isolate,
            normalized_options,
            key,
            method_name,
            SpanStringViewBasicStringViewConst::from_array_arr::<21>(GET_TEMPORAL_UNIT_VALUED_OPTION_STRS.p()),
            SpanUnitValue::from_array_arr::<21>(GET_TEMPORAL_UNIT_VALUED_OPTION_ENUMS.p()),
            {
                rt::local!(v = optional::<optional<u32>>::construct_from_optional(&raw const wrapped_default));
                *v
            },
        ),
        &raw mut value,
    ) {
        return Maybe::<optional<Unit>>::from_null_maybe_type(NULL_MAYBE);
    }
    // 7. If value is undefined, return unset.
    // 8. If value is "auto", return auto.
    // 9. Return the value in the "Value" column of Table 21 corresponding to the
    // row with value in its "Singular property name" or "Plural property name"
    // column.
    if value.base.base.base.base.base.has_value() {
        just_move::<optional<Unit>>(optional::<Unit>::from_v(Unit::new(*optional::<u32>::value_mut(&raw mut value))))
    } else {
        just_move::<optional<Unit>>(optional::<Unit>::from_nullopt_t(NULLOPT))
    }
}

// 1. Let allowedStrings be a List containing all values in the "Singular
// property name" and "Plural property name" columns of Table 21, except the
// header row.
// 2. Append "auto" to allowedStrings.
// 3. NOTE: For each singular Temporal unit name that is contained within
// allowedStrings, the corresponding plural name is also contained within it.

pub static GET_TEMPORAL_UNIT_VALUED_OPTION_STRS: rt::Const<ArrayStringView21> = rt::Const::new(ArrayStringView21 {
    __elems: [
        basic_string_view::<i8, CharTraitsI8> { __data: c"year".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"month".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"week".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"day".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"hour".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"minute".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"second".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"millisecond".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"microsecond".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"nanosecond".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> { __data: c"auto".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"years".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"months".as_ptr(), __size: 6, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"weeks".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"days".as_ptr(), __size: 4, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"hours".as_ptr(), __size: 5, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"minutes".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> { __data: c"seconds".as_ptr(), __size: 7, _of: std::marker::PhantomData },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"milliseconds".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"microseconds".as_ptr(),
            __size: 12,
            _of: std::marker::PhantomData,
        },
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"nanoseconds".as_ptr(),
            __size: 11,
            _of: std::marker::PhantomData,
        },
    ],
});

pub static GET_TEMPORAL_UNIT_VALUED_OPTION_ENUMS: rt::Const<ArrayUnitValue> = rt::Const::new(ArrayUnitValue {
    __elems: [
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::YEAR, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MONTH, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::WEEK, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::DAY, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::HOUR, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MINUTE, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::SECOND, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MILLISECOND, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MICROSECOND, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::NANOSECOND, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::AUTO, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::YEAR, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MONTH, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::WEEK, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::DAY, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::HOUR, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MINUTE, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::SECOND, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MILLISECOND, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::MICROSECOND, __engaged: true },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        optional::<u32> {
            base: __optional_move_assign_base::<u32> {
                base: __optional_copy_assign_base::<u32> {
                    base: OptionalMoveBaseUnitValue {
                        base: __optional_copy_base::<u32> {
                            base: OptionalStorageBaseUnitValue {
                                base: OptionalDestructBaseTrue::<u32> { __val: Unit::NANOSECOND, __engaged: true },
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

pub unsafe fn validate_temporal_unit_value(
    isolate: *mut Isolate,
    mut value_or_unset: optional<Unit>,
    unit_group: UnitGroup,
    extra_values: optional<Unit>,
) -> MaybeVoid {
    // 1. If value is unset, return unused.
    if !value_or_unset.base.base.base.base.base.has_value() {
        return just_void();
    }
    let value = *optional::<Unit>::value_mut(&raw mut value_or_unset);
    // 2. If extraValues is present and extraValues contains value, return unused.
    if eq_v_unit(&raw const extra_values, &raw const value) {
        return just_void();
    }
    // 3. Let category be the value in the “Category” column of the row of Table
    // 21 whose “Value” column contains value. If there is no such row, throw a
    // range_error exception.
    // 4. If category is date and unitGroup is date or datetime, return unused.
    // 5. If category is time and unitGroup is time or datetime, return unused.
    match value.to_unit_value() {
        Unit::AUTO => {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<27>(
                            Isolate::factory(isolate),
                            rt::literal(b"Auto unit not allowed here\0"),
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
            return MaybeVoid::from_null_maybe_type(NULL_MAYBE);
        }
        Unit::YEAR | Unit::MONTH | Unit::WEEK | Unit::DAY => {
            if matches!(unit_group, UnitGroup::Date | UnitGroup::DateTime) {
                return just_void();
            } else {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<34>(
                                Isolate::factory(isolate),
                                rt::literal(b"Found date unit, expect time unit\0"),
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
                return MaybeVoid::from_null_maybe_type(NULL_MAYBE);
            }
        }
        _ => {
            if matches!(unit_group, UnitGroup::Time | UnitGroup::DateTime) {
                return just_void();
            }
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<34>(
                            Isolate::factory(isolate),
                            rt::literal(b"Found date unit, expect time unit\0"),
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
            return MaybeVoid::from_null_maybe_type(NULL_MAYBE);
        }
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-canonicalizecalendar
pub unsafe fn canonicalize_calendar(isolate: *mut Isolate, calendar: DirectHandle<String>) -> Maybe<AnyCalendarKind> {
    rt::object!(basic_string<i8>, s = String::to_std_string(calendar.arrow().arrow().arrow()));
    // 2. If calendars does not contain the ASCII-lowercase of id, throw a
    // range_error exception.
    transform_i8_fn(
        <basic_string<i8>>::begin(s),
        <basic_string<i8>>::end(s),
        <basic_string<i8>>::begin(s),
        Some(tolower),
    );
    let mut cal = AnyCalendarKind::get_for_str(<basic_string<i8>>::to_string_view(s));
    if !cal.base.base.base.base.base.has_value() {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_handle::<DirectHandle<String>, String>(
                    Isolate::factory(isolate),
                    MessageTemplate::TemporalWithArg,
                    Factory::new_string_from_static_chars::<22>(
                        Isolate::factory(isolate),
                        rt::literal(b"Unknown calendar type\0"),
                        AllocationType::Young,
                    ),
                    calendar,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<AnyCalendarKind>::from_null_maybe_type(NULL_MAYBE);
    }
    // Other steps unnecessary, we're not storing these as -u- values but rather
    // as enums.
    just::<AnyCalendarKind>(*optional::<AnyCalendarKind>::value_mut(&raw mut cal))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-getroundingincrementoption
pub unsafe fn get_rounding_increment_option(
    isolate: *mut Isolate,
    normalized_options: DirectHandle<JSReceiver>,
) -> Maybe<u32> {
    let mut value = DirectHandle::<Object>::new();
    // 1. Let value be ? Get(options, "roundingIncrement").
    if !JSReceiver::get_property(
        isolate,
        normalized_options,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::rounding_increment_string::<
            Isolate,
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        )),
    )
    .to_direct_handle(&raw mut value)
    {
        return Maybe::from_null_maybe_type_null_maybe_type_3(NULL_MAYBE);
    }
    // 2. If value is undefined, return 1𝔽.
    if is_undefined_object(value.deref_object()) {
        return just_move::<u32>(1);
    }
    // 3. Let integerIncrement be ? ToIntegerWithTruncation(value).
    let mut integer_increment = 0.0f64;
    if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, value), &raw mut integer_increment) {
        return Maybe::from_null_maybe_type_null_maybe_type_3(NULL_MAYBE);
    }
    // 4. If integerIncrement < 1 or integerIncrement > 10**9, throw a RangeError
    // exception.
    if integer_increment < 1.0 || integer_increment > 1e9 {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<22>(
                        Isolate::factory(isolate),
                        INTEGER_OUT_OF_RANGE.p(),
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
        return Maybe::from_null_maybe_type_null_maybe_type_3(NULL_MAYBE);
    }
    just_move::<u32>(rt::f64_to_u32(integer_increment))
}

/// sec-temporal-getroundingmodeoption
pub unsafe fn get_rounding_mode_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    fallback: RoundingMode,
    method_name: *const i8,
) -> Maybe<RoundingMode> {
    // 1. Return ? GetOption(normalizedOptions, "roundingMode", "string", «
    // "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
    // "halfTrunc", "halfEven" », fallback).

    get_string_option_string_view::<RoundingMode>(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::rounding_mode_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<9>(&to_array(&[
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"ceil".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"floor".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"expand".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"trunc".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"halfCeil".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"halfFloor".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"halfExpand".as_ptr(),
                __size: 10,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"halfTrunc".as_ptr(),
                __size: 9,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"halfEven".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<RoundingMode, *const RoundingMode>::from_array_arr::<9>(GET_ROUNDING_MODE_OPTION_VALUES.p()),
        optional::<RoundingMode>::from_v_ref(fallback),
    )
}

// 1. Return ? GetOption(normalizedOptions, "roundingMode", "string", «
// "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
// "halfTrunc", "halfEven" », fallback).

pub static GET_ROUNDING_MODE_OPTION_VALUES: rt::Const<array<RoundingMode, 9>> =
    rt::Const::new(array::<RoundingMode, 9> {
        __elems: [
            RoundingMode { value: RoundingMode::CEIL },
            RoundingMode { value: RoundingMode::FLOOR },
            RoundingMode { value: RoundingMode::EXPAND },
            RoundingMode { value: RoundingMode::TRUNC },
            RoundingMode { value: RoundingMode::HALF_CEIL },
            RoundingMode { value: RoundingMode::HALF_FLOOR },
            RoundingMode { value: RoundingMode::HALF_EXPAND },
            RoundingMode { value: RoundingMode::HALF_TRUNC },
            RoundingMode { value: RoundingMode::HALF_EVEN },
        ],
    });

/// https://tc39.es/proposal-temporal/#sec-temporal-getshowoffsetoption
pub unsafe fn get_temporal_show_offset_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<DisplayOffset> {
    // 1. Let stringValue be ?GetOption(options, "offset", string, « "auto",
    // "never" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. Return auto.
    get_string_option_string_view::<DisplayOffset>(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::offset_string::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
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
                __data: c"never".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<DisplayOffset, *const DisplayOffset>::from_array_arr::<2>(GET_TEMPORAL_SHOW_OFFSET_OPTION_VALUES.p()),
        optional::<DisplayOffset>::from_v_4(DisplayOffset::AUTO),
    )
}

/// 1. Let stringValue be ?GetOption(options, "offset", string, « "auto",
/// "never" », "auto").
/// 2. If stringValue is "never", return never.
/// 3. Return auto.
pub static GET_TEMPORAL_SHOW_OFFSET_OPTION_VALUES: rt::Const<array<DisplayOffset, 2>> =
    rt::Const::new(array::<DisplayOffset, 2> {
        __elems: [DisplayOffset { value: DisplayOffset::AUTO }, DisplayOffset { value: DisplayOffset::NEVER }],
    });

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalshowtimezonenameoption
pub unsafe fn get_temporal_show_time_zone_name_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<DisplayTimeZone> {
    // 1. Let stringValue be ? GetOption(options, "timeZoneName", string, «
    // "auto", "never", "critical" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. If stringValue is "critical", return critical.
    get_string_option_string_view::<DisplayTimeZone>(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::time_zone_name_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<3>(&to_array_3::<
            *const [basic_string_view<i8, CharTraitsI8>; 3],
            basic_string_view<i8, CharTraitsI8>,
        >(&[
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"auto".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"never".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"critical".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<DisplayTimeZone, *const DisplayTimeZone>::from_array_arr::<3>(
            GET_TEMPORAL_SHOW_TIME_ZONE_NAME_OPTION_VALUES.p(),
        ),
        optional::<DisplayTimeZone>::from_v_4(DisplayTimeZone::AUTO),
    )
}

/// 1. Let stringValue be ? GetOption(options, "timeZoneName", string, «
/// "auto", "never", "critical" », "auto").
/// 2. If stringValue is "never", return never.
/// 3. If stringValue is "critical", return critical.
pub static GET_TEMPORAL_SHOW_TIME_ZONE_NAME_OPTION_VALUES: rt::Const<array<DisplayTimeZone, 3>> =
    rt::Const::new(array::<DisplayTimeZone, 3> {
        __elems: [
            DisplayTimeZone { value: DisplayTimeZone::AUTO },
            DisplayTimeZone { value: DisplayTimeZone::NEVER },
            DisplayTimeZone { value: DisplayTimeZone::CRITICAL },
        ],
    });

/// https://tc39.es/proposal-temporal/#sec-temporal-getdifferencesettings
///
/// This does not perform any validity checks, it only does the minimum needed
/// to construct a DifferenceSettings object. temporal_rs handles the rest
pub unsafe fn get_difference_settings_without_checks(
    isolate: *mut Isolate,
    options_obj: DirectHandle<Object>,
    unit_group: UnitGroup,
    fallback_smallest_unit: optional<Unit>,
    method_name: *const i8,
) -> Maybe<DifferenceSettings> {
    let mut options = DirectHandle::<JSReceiver>::new();
    // 1. Set options to ? GetOptionsObject(options).
    if !get_options_object(isolate, options_obj, method_name).to(&raw mut options) {
        return Maybe::<DifferenceSettings>::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. Let largestUnit be ? GetTemporalUnitValuedOption(options, "largestUnit",
    // unset).
    let mut largest_unit = optional::<Unit>::new();
    if !Maybe::<optional<Unit>>::to_optional_ptr(
        &get_temporal_unit_valued_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::largest_unit_string::<
                Isolate,
            >(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )),
            DefaultValue::Unset,
            method_name,
        ),
        &raw mut largest_unit,
    ) {
        return Maybe::<DifferenceSettings>::from_null_maybe_type(NULL_MAYBE);
    }
    // 4. Let roundingIncrement be ?GetRoundingIncrementOption(options).
    let mut rounding_increment: u32 = 0;
    if !Maybe::<u32>::to(&get_rounding_increment_option(isolate, options), &raw mut rounding_increment) {
        return Maybe::<DifferenceSettings>::from_null_maybe_type(NULL_MAYBE);
    }
    // 5. Let roundingMode be ?GetRoundingModeOption(options, trunc).
    let mut rounding_mode = RoundingMode::new();
    if !Maybe::<RoundingMode>::to(
        &get_rounding_mode_option(
            isolate,
            options,
            RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
            method_name,
        ),
        &raw mut rounding_mode,
    ) {
        return Maybe::<DifferenceSettings>::from_null_maybe_type(NULL_MAYBE);
    }
    // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(options,
    // "smallestUnit", unset).
    let mut smallest_unit = optional::<Unit>::new();
    if !Maybe::<optional<Unit>>::to_optional_ptr(
        &get_temporal_unit_valued_option(
            isolate,
            options,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
            DefaultValue::Unset,
            method_name,
        ),
        &raw mut smallest_unit,
    ) {
        return Maybe::<DifferenceSettings>::from_null_maybe_type(NULL_MAYBE);
    }
    // remaining steps are validation, to be performed later

    just_move_4::<DifferenceSettings>(&mut DifferenceSettings {
        largest_unit,
        smallest_unit,
        rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
        increment: optional::<u32>::from_v_ref(rounding_increment),
    })
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalshowcalendarnameoption
pub unsafe fn get_temporal_show_calendar_name_option(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
    method_name: *const i8,
) -> Maybe<DisplayCalendar> {
    // 1. Return ? GetOption(normalizedOptions, "calendarName", « String », «
    // "auto", "always", "never" », "auto").
    get_string_option_string_view::<DisplayCalendar>(
        isolate,
        options,
        DirectHandle::<String>::from_handle_internalized_string(
            FactoryBase::<Factory>::calendar_name_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        ),
        method_name,
        SpanStringViewBasicStringViewConst::from_array_arr::<4>(&to_array_4::<
            *const [basic_string_view<i8, CharTraitsI8>; 4],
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
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"never".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"critical".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        ])),
        span::<DisplayCalendar, *const DisplayCalendar>::from_array_arr::<4>(&to_array_4::<
            *mut [DisplayCalendar; 4],
            DisplayCalendar,
        >(&mut [
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::AUTO),
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::ALWAYS),
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::NEVER),
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::CRITICAL),
        ])),
        optional::<DisplayCalendar>::from_v_4(DisplayCalendar::AUTO),
    )
}

/// convenience method for getting the "calendar" field off of a Temporal object
pub unsafe fn extract_calendar_from(
    isolate: *mut Isolate,
    calendar_like: TaggedHeapObject,
) -> optional<AnyCalendarKind> {
    let instance_type = Map::instance_type(HeapObject::map(calendar_like.arrow()).arrow());
    // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // i. Return temporalCalendarLike.[[Calendar]].
    if is_js_temporal_plain_date(instance_type) {
        return optional::from_v(Calendar::kind(PlainDate::calendar(CppGCManagedPtr::<PlainDate>::arrow(
            &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
                cast::<TaggedHeapObject, Tagged<JSTemporalPlainDate>, JSTemporalPlainDate, HeapObject>(calendar_like)
                    .arrow(),
            ))
            .0,
        ))));
    } else if is_js_temporal_plain_date_time(instance_type) {
        return optional::from_v(Calendar::kind(PlainDateTime::calendar(CppGCManagedPtr::<PlainDateTime>::arrow(
            &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(
                cast::<TaggedHeapObject, Tagged<JSTemporalPlainDateTime>, JSTemporalPlainDateTime, HeapObject>(
                    calendar_like,
                )
                .arrow(),
            ))
            .0,
        ))));
    } else if is_js_temporal_plain_month_day(instance_type) {
        return optional::from_v(Calendar::kind(PlainMonthDay::calendar(CppGCManagedPtr::<PlainMonthDay>::arrow(
            &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(
                cast::<TaggedHeapObject, Tagged<JSTemporalPlainMonthDay>, JSTemporalPlainMonthDay, HeapObject>(
                    calendar_like,
                )
                .arrow(),
            ))
            .0,
        ))));
    } else if is_js_temporal_plain_year_month(instance_type) {
        return optional::from_v(Calendar::kind(PlainYearMonth::calendar(CppGCManagedPtr::<PlainYearMonth>::arrow(
            &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(
                cast::<TaggedHeapObject, Tagged<JSTemporalPlainYearMonth>, JSTemporalPlainYearMonth, HeapObject>(
                    calendar_like,
                )
                .arrow(),
            ))
            .0,
        ))));
    } else if is_js_temporal_zoned_date_time(instance_type) {
        return optional::from_v(Calendar::kind(ZonedDateTime::calendar(CppGCManagedPtr::<ZonedDateTime>::arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                cast::<TaggedHeapObject, Tagged<JSTemporalZonedDateTime>, JSTemporalZonedDateTime, HeapObject>(
                    calendar_like,
                )
                .arrow(),
            ))
            .0,
        ))));
    }
    optional::from_nullopt_t(NULLOPT)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn to_temporal_calendar_identifier(
    isolate: *mut Isolate,
    calendar_like: DirectHandle<Object>,
) -> Maybe<AnyCalendarKind> {
    // 1. If temporalCalendarLike is an Object, then
    if is_heap_object(calendar_like.deref_object()) {
        // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
        // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
        // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
        // internal slot, then
        //
        //  i. Return temporalCalendarLike.[[Calendar]].
        let mut cal_field = extract_calendar_from(
            isolate,
            cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(calendar_like.deref_object()),
        );
        if cal_field.base.base.base.base.base.has_value() {
            return just::<AnyCalendarKind>(*optional::<AnyCalendarKind>::value_mut(&raw mut cal_field));
        }
    }
    // 2. If temporalCalendarLike is not a String, throw a TypeError exception.
    if !is_string(calendar_like.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<55>(
                        Isolate::factory(isolate),
                        rt::literal(b"Calendar must be string or calendared Temporal object.\0"),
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
        return Maybe::<AnyCalendarKind>::from_null_maybe_type(NULL_MAYBE);
    }
    rt::object!(
        basic_string<i8>,
        stdstr = String::to_std_string(
            cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(calendar_like).arrow().arrow().arrow()
        )
    );
    // 3. Let identifier be ?ParseTemporalCalendarString(temporalCalendarLike).
    // 4. Return ?CanonicalizeCalendar(identifier).
    let mut kind = AnyCalendarKind::parse_temporal_calendar_string(<basic_string<i8>>::to_string_view(stdstr));
    if kind.base.base.base.base.base.has_value() {
        return just::<AnyCalendarKind>(*optional::<AnyCalendarKind>::value_mut(&raw mut kind));
    } else {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<24>(
                        Isolate::factory(isolate),
                        rt::literal(b"Invalid calendar string\0"),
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
        return Maybe::<AnyCalendarKind>::from_null_maybe_type(NULL_MAYBE);
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn get_temporal_calendar_identifier_with_iso_default(
    isolate: *mut Isolate,
    options: DirectHandle<JSReceiver>,
) -> Maybe<AnyCalendarKind> {
    // 1. If item has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // a. Return item.[[Calendar]].
    if is_heap_object_heap_object(options.deref().base) {
        let mut cal_field = extract_calendar_from(
            isolate,
            cast::<Tagged<JSReceiver>, TaggedHeapObject, HeapObject, JSReceiver>(options.deref()),
        );
        if cal_field.base.base.base.base.base.has_value() {
            return just::<AnyCalendarKind>(*optional::<AnyCalendarKind>::value_mut(&raw mut cal_field));
        }
    }
    // 2. Let calendarLike be ?Get(item, "calendar").
    let mut calendar = DirectHandle::<Object>::new();
    if !JSReceiver::get_property(
        isolate,
        options,
        DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        )),
    )
    .to_direct_handle(&raw mut calendar)
    {
        return Maybe::<AnyCalendarKind>::from_null_maybe_type(NULL_MAYBE);
    }
    // 3. If calendarLike is undefined, then
    if is_undefined_object(calendar.deref_object()) {
        // a. Return "iso8601".
        return just_move::<AnyCalendarKind>(AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO));
    }
    to_temporal_calendar_identifier(isolate, calendar)
}

pub static TO_STRING_AUTO: rt::Const<ToStringRoundingOptions> = rt::Const::new(rt::zeroed());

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
pub unsafe fn generic_temporal_to_string<JSType: Copy, T: Copy>(
    isolate: *mut Isolate,
    val: DirectHandle<JSType>,
    method: rt::MemberFn,
    args: DisplayCalendar,
) -> MaybeDirectHandle<String>
where
    JSType: WrappedRust<T>,
{
    rt::scoped!(
        CppGCManagedPtr<T>,
        rust_object = <JSType as WrappedRust<T>>::wrapped_rust(val.arrow().arrow().arrow())
    );
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(basic_string<i8>);
    let object = CppGCManagedPtr::<T>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut basic_string<i8>, *const T, u32), _>(object)(
        &raw mut output,
        method.adjust(object),
        rt::same_bytes(args),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(&raw const output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

pub unsafe fn generic_temporal_to_string_display_calendar_value<JSType: Copy, T: Copy>(
    isolate: *mut Isolate,
    val: DirectHandle<JSType>,
    method: rt::MemberFn,
    args: DisplayCalendarValue,
) -> MaybeDirectHandle<String>
where
    JSType: WrappedRust<T>,
{
    rt::scoped!(
        CppGCManagedPtr<T>,
        rust_object = <JSType as WrappedRust<T>>::wrapped_rust(val.arrow().arrow().arrow())
    );
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(basic_string<i8>);
    let object = CppGCManagedPtr::<T>::raw(&raw mut rust_object);
    method.get::<unsafe fn(*mut basic_string<i8>, *const T, u32), _>(object)(
        &raw mut output,
        method.adjust(object),
        rt::same_bytes(DisplayCalendar::from_display_calendar_value(args)),
    );
    let _output = rt::guard(&raw mut output);
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(&raw const output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

/// Same as the above, but bubbles out Rust errors
pub unsafe fn generic_temporal_to_string_2<JSType: Copy, T: Copy>(
    isolate: *mut Isolate,
    val: DirectHandle<JSType>,
    method: rt::MemberFn,
    args: ToStringRoundingOptions,
) -> MaybeDirectHandle<String>
where
    JSType: WrappedRust_2<T>,
{
    rt::scoped!(
        CppGCManagedPtr<T>,
        rust_object = <JSType as WrappedRust_2<T>>::wrapped_rust(val.arrow().arrow().arrow())
    );
    rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t, ResultString);
        rt::temp!(t_2, Maybe<basic_string<i8>>);
        extract_rust_result_string(t_2.p(), isolate, {
            let object = CppGCManagedPtr::<T>::raw(&raw mut rust_object);
            method.get::<unsafe fn(*mut ResultString, *const T, ToStringRoundingOptions), _>(object)(
                t.p(),
                method.adjust(object),
                args,
            );
            t.live()
        });
        !Maybe::<basic_string<i8>>::move_to(t_2.live(), output)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

pub unsafe fn generic_temporal_to_string_nullopt_t(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalInstant>,
    method: rt::MemberFn,
    args: nullopt_t,
    args_5: ToStringRoundingOptions,
    args_6: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<Instant>, rust_object = JSTemporalInstant::wrapped_rust(val.arrow().arrow().arrow()));
    rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t, ResultString);
        rt::temp!(t_2, Maybe<basic_string<i8>>);
        extract_rust_result_string(t_2.p(), isolate, {
            let object = CppGCManagedPtr::<Instant>::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut ResultString,
                *const Instant,
                optional<TimeZone>,
                ToStringRoundingOptions,
                *const Provider,
            ), _>(object)(
                t.p(),
                method.adjust(object),
                optional::<TimeZone>::from_nullopt_t(args),
                args_5,
                args_6.to_provider_ref(),
            );
            t.live()
        });
        !Maybe::<basic_string<i8>>::move_to(t_2.live(), output)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

pub unsafe fn generic_temporal_to_string_time_zone(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalInstant>,
    method: rt::MemberFn,
    args: optional<TimeZone>,
    args_5: ToStringRoundingOptions,
    args_6: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<Instant>, rust_object = JSTemporalInstant::wrapped_rust(val.arrow().arrow().arrow()));
    rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t, ResultString);
        rt::temp!(t_2, Maybe<basic_string<i8>>);
        extract_rust_result_string(t_2.p(), isolate, {
            let object = CppGCManagedPtr::<Instant>::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut ResultString,
                *const Instant,
                optional<TimeZone>,
                ToStringRoundingOptions,
                *const Provider,
            ), _>(object)(t.p(), method.adjust(object), args, args_5, args_6.to_provider_ref());
            t.live()
        });
        !Maybe::<basic_string<i8>>::move_to(t_2.live(), output)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

pub unsafe fn generic_temporal_to_string_to_string_rounding_options_display_calendar(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
    args: ToStringRoundingOptions,
    args_5: DisplayCalendar,
) -> MaybeDirectHandle<String> {
    rt::scoped!(
        CppGCManagedPtr<PlainDateTime>,
        rust_object = JSTemporalPlainDateTime::wrapped_rust(val.arrow().arrow().arrow())
    );
    rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t, ResultString);
        rt::temp!(t_2, Maybe<basic_string<i8>>);
        extract_rust_result_string(t_2.p(), isolate, {
            let object = CppGCManagedPtr::<PlainDateTime>::raw(&raw mut rust_object);
            method.get::<unsafe fn(*mut ResultString, *const PlainDateTime, ToStringRoundingOptions, u32), _>(object)(
                t.p(),
                method.adjust(object),
                args,
                rt::same_bytes(args_5),
            );
            t.live()
        });
        !Maybe::<basic_string<i8>>::move_to(t_2.live(), output)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

pub unsafe fn generic_temporal_to_string_to_string_rounding_options_display_calendar_value(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
    args: ToStringRoundingOptions,
    args_5: DisplayCalendarValue,
) -> MaybeDirectHandle<String> {
    rt::scoped!(
        CppGCManagedPtr<PlainDateTime>,
        rust_object = JSTemporalPlainDateTime::wrapped_rust(val.arrow().arrow().arrow())
    );
    rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t, ResultString);
        rt::temp!(t_2, Maybe<basic_string<i8>>);
        extract_rust_result_string(t_2.p(), isolate, {
            let object = CppGCManagedPtr::<PlainDateTime>::raw(&raw mut rust_object);
            method.get::<unsafe fn(*mut ResultString, *const PlainDateTime, ToStringRoundingOptions, u32), _>(object)(
                t.p(),
                method.adjust(object),
                args,
                rt::same_bytes(DisplayCalendar::from_display_calendar_value(args_5)),
            );
            t.live()
        });
        !Maybe::<basic_string<i8>>::move_to(t_2.live(), output)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

pub unsafe fn generic_temporal_to_string_display_offset(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
    args: DisplayOffset,
    args_5: DisplayTimeZone,
    args_6: DisplayCalendar,
    args_7: ToStringRoundingOptions,
    args_8: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        rust_object = JSTemporalZonedDateTime::wrapped_rust(val.arrow().arrow().arrow())
    );
    rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t, ResultString);
        rt::temp!(t_2, Maybe<basic_string<i8>>);
        extract_rust_result_string(t_2.p(), isolate, {
            let object = CppGCManagedPtr::<ZonedDateTime>::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut ResultString,
                *const ZonedDateTime,
                u32,
                u32,
                u32,
                ToStringRoundingOptions,
                *const Provider,
            ), _>(object)(
                t.p(),
                method.adjust(object),
                rt::same_bytes(args),
                rt::same_bytes(args_5),
                rt::same_bytes(args_6),
                args_7,
                args_8.to_provider_ref(),
            );
            t.live()
        });
        !Maybe::<basic_string<i8>>::move_to(t_2.live(), output)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

pub unsafe fn generic_temporal_to_string_display_offset_value(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
    args: DisplayOffsetValue,
    args_5: DisplayTimeZoneValue,
    args_6: DisplayCalendarValue,
    args_7: ToStringRoundingOptions,
    args_8: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        rust_object = JSTemporalZonedDateTime::wrapped_rust(val.arrow().arrow().arrow())
    );
    rt::object!(basic_string<i8>, output = <basic_string<i8>>::construct());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        rt::temp!(t, ResultString);
        rt::temp!(t_2, Maybe<basic_string<i8>>);
        extract_rust_result_string(t_2.p(), isolate, {
            let object = CppGCManagedPtr::<ZonedDateTime>::raw(&raw mut rust_object);
            method.get::<unsafe fn(
                *mut ResultString,
                *const ZonedDateTime,
                u32,
                u32,
                u32,
                ToStringRoundingOptions,
                *const Provider,
            ), _>(object)(
                t.p(),
                method.adjust(object),
                rt::same_bytes(DisplayOffset::from_display_offset_value(args)),
                rt::same_bytes(DisplayTimeZone::from_display_time_zone_value(args_5)),
                rt::same_bytes(DisplayCalendar::from_display_calendar_value(args_6)),
                args_7,
                args_8.to_provider_ref(),
            );
            t.live()
        });
        !Maybe::<basic_string<i8>>::move_to(t_2.live(), output)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(output));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}

// ====== Record operations ======

pub static NULL_PARTIAL_DATE: rt::Const<PartialDate> = rt::Const::new(PartialDate {
    year: optional::<i32> {
        base: __optional_move_assign_base::<i32> {
            base: __optional_copy_assign_base::<i32> {
                base: OptionalMoveBaseUCollationResult {
                    base: __optional_copy_base::<i32> {
                        base: OptionalStorageBaseUCollationResult {
                            base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    month: optional::<u8> {
        base: __optional_move_assign_base::<u8> {
            base: __optional_copy_assign_base::<u8> {
                base: OptionalMoveBaseU8 {
                    base: __optional_copy_base::<u8> {
                        base: OptionalStorageBaseU8 {
                            base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    month_code: basic_string_view::<i8, CharTraitsI8> {
        __data: rt::EMPTY.as_ptr(),
        __size: 0,
        _of: std::marker::PhantomData,
    },
    day: optional::<u8> {
        base: __optional_move_assign_base::<u8> {
            base: __optional_copy_assign_base::<u8> {
                base: OptionalMoveBaseU8 {
                    base: __optional_copy_base::<u8> {
                        base: OptionalStorageBaseU8 {
                            base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    era: basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData },
    era_year: optional::<i32> {
        base: __optional_move_assign_base::<i32> {
            base: __optional_copy_assign_base::<i32> {
                base: OptionalMoveBaseUCollationResult {
                    base: __optional_copy_base::<i32> {
                        base: OptionalStorageBaseUCollationResult {
                            base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    calendar: AnyCalendarKind { value: AnyCalendarKind::ISO },
});

pub static NULL_PARTIAL_TIME: rt::Const<PartialTime> = rt::Const::new(rt::zeroed());

pub static NULL_PARTIAL_ZONED_DATE_TIME: rt::Const<PartialZonedDateTime> = rt::Const::new(PartialZonedDateTime {
    date: PartialDate {
        year: optional::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseUCollationResult {
                        base: __optional_copy_base::<i32> {
                            base: OptionalStorageBaseUCollationResult {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        month: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        month_code: basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
        day: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        era: basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
        era_year: optional::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseUCollationResult {
                        base: __optional_copy_base::<i32> {
                            base: OptionalStorageBaseUCollationResult {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        calendar: AnyCalendarKind { value: AnyCalendarKind::ISO },
    },
    time: PartialTime {
        hour: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        minute: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        second: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        millisecond: optional::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseU16 {
                        base: __optional_copy_base::<u16> {
                            base: OptionalStorageBaseU16 {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        microsecond: optional::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseU16 {
                        base: __optional_copy_base::<u16> {
                            base: OptionalStorageBaseU16 {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        nanosecond: optional::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseU16 {
                        base: __optional_copy_base::<u16> {
                            base: OptionalStorageBaseU16 {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
    },
    offset: OptionalStringView {
        base: OptionalMoveAssignBaseStringView {
            base: OptionalCopyAssignBaseStringView {
                base: OptionalMoveBaseStringView {
                    base: OptionalCopyBaseStringView {
                        base: OptionalStorageBaseStringView {
                            base: OptionalDestructBaseStringView {
                                __val: basic_string_view::<i8, CharTraitsI8> {
                                    __data: std::ptr::null::<i8>(),
                                    __size: 0,
                                    _of: std::marker::PhantomData,
                                },
                                __engaged: false,
                            },
                            _of: std::marker::PhantomData,
                        },
                    },
                    _of: std::marker::PhantomData,
                },
            },
        },
    },
    timezone: optional::<TimeZone> {
        base: __optional_move_assign_base::<TimeZone> {
            base: __optional_copy_assign_base::<TimeZone> {
                base: OptionalMoveBaseTimeZone {
                    base: __optional_copy_base::<TimeZone> {
                        base: OptionalStorageBaseTimeZone {
                            base: OptionalDestructBaseTrue::<TimeZone> {
                                __val: TimeZone {
                                    offset_minutes: 0,
                                    resolved_id: 0,
                                    normalized_id: 0,
                                    is_iana_id: false,
                                },
                                __engaged: false,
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

pub static NULL_PARTIAL_DATE_TIME: rt::Const<PartialDateTime> = rt::Const::new(PartialDateTime {
    date: PartialDate {
        year: optional::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseUCollationResult {
                        base: __optional_copy_base::<i32> {
                            base: OptionalStorageBaseUCollationResult {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        month: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        month_code: basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
        day: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        era: basic_string_view::<i8, CharTraitsI8> {
            __data: rt::EMPTY.as_ptr(),
            __size: 0,
            _of: std::marker::PhantomData,
        },
        era_year: optional::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseUCollationResult {
                        base: __optional_copy_base::<i32> {
                            base: OptionalStorageBaseUCollationResult {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        calendar: AnyCalendarKind { value: AnyCalendarKind::ISO },
    },
    time: PartialTime {
        hour: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        minute: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        second: optional::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseU8 {
                        base: __optional_copy_base::<u8> {
                            base: OptionalStorageBaseU8 {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        millisecond: optional::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseU16 {
                        base: __optional_copy_base::<u16> {
                            base: OptionalStorageBaseU16 {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        microsecond: optional::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseU16 {
                        base: __optional_copy_base::<u16> {
                            base: OptionalStorageBaseU16 {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: std::marker::PhantomData,
                            },
                        },
                        _of: std::marker::PhantomData,
                    },
                },
            },
        },
        nanosecond: optional::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseU16 {
                        base: __optional_copy_base::<u16> {
                            base: OptionalStorageBaseU16 {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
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
    pub hour: optional<f64>,
    pub minute: optional<f64>,
    pub second: optional<f64>,
    pub millisecond: optional<f64>,
    pub microsecond: optional<f64>,
    pub nanosecond: optional<f64>,
}

impl TimeRecord {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            minute: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            second: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            millisecond: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            microsecond: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            nanosecond: optional::<f64>::from_nullopt_t_f64(NULLOPT),
        }
    }
}

impl scope::New for TimeRecord {
    #[inline(always)]
    unsafe fn new() -> Self { TimeRecord::new() }
}

impl TimeRecord {
    /// https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    ///
    /// N.B. The spec implicitly assumes all fields are set; however
    /// we plan to call this in contexts where they are not (e.g. during
    /// .with(). Fortunately, )
    pub unsafe fn regulate(this: *mut Self, isolate: *mut Isolate, overflow: ArithmeticOverflow) -> Maybe<PartialTime> {
        let mut partial = *NULL_PARTIAL_TIME.p();
        // 1. If overflow is constrain, then
        if overflow.to_arithmetic_overflow_value() == ArithmeticOverflow::CONSTRAIN {
            // a. Set hour to the result of clamping hour between 0 and 23.
            if (*this).hour.base.base.base.base.base.has_value() {
                partial.hour = optional::<u8>::from_v(clamp_integral_double_u8(
                    *optional::<f64>::value_mut(&raw mut (*this).hour),
                    0,
                    23,
                ));
            }
            // b. Set minute to the result of clamping minute between 0 and 59.
            if (*this).minute.base.base.base.base.base.has_value() {
                partial.minute = optional::<u8>::from_v(clamp_integral_double_u8(
                    *optional::<f64>::value_mut(&raw mut (*this).minute),
                    0,
                    59,
                ));
            }
            // c. Set second to the result of clamping second between 0 and 59.
            if (*this).second.base.base.base.base.base.has_value() {
                partial.second = optional::<u8>::from_v(clamp_integral_double_u8(
                    *optional::<f64>::value_mut(&raw mut (*this).second),
                    0,
                    59,
                ));
            }
            // d. Set millisecond to the result of clamping millisecond between 0 and
            // 999.
            if (*this).millisecond.base.base.base.base.base.has_value() {
                partial.millisecond = optional::<u16>::from_v(clamp_integral_double_u16(
                    *optional::<f64>::value_mut(&raw mut (*this).millisecond),
                    0,
                    999,
                ));
            }
            // e. Set microsecond to the result of clamping microsecond between 0 and
            // 999.
            if (*this).microsecond.base.base.base.base.base.has_value() {
                partial.microsecond = optional::<u16>::from_v(clamp_integral_double_u16(
                    *optional::<f64>::value_mut(&raw mut (*this).microsecond),
                    0,
                    999,
                ));
            }
            // f. Set nanosecond to the result of clamping nanosecond between 0 and 999.
            if (*this).nanosecond.base.base.base.base.base.has_value() {
                partial.nanosecond = optional::<u16>::from_v(clamp_integral_double_u16(
                    *optional::<f64>::value_mut(&raw mut (*this).nanosecond),
                    0,
                    999,
                ));
            }
        } else {
            // b. If IsValidTime(hour, minute, second, millisecond, microsecond,
            // nanosecond) is false, throw a range_error exception.
            if !is_valid_time(
                optional::<f64>::value_or_2(&raw const (*this).hour, &mut 0),
                optional::<f64>::value_or_2(&raw const (*this).minute, &mut 0),
                optional::<f64>::value_or_2(&raw const (*this).second, &mut 0),
                optional::<f64>::value_or_2(&raw const (*this).millisecond, &mut 0),
                optional::<f64>::value_or_2(&raw const (*this).microsecond, &mut 0),
                optional::<f64>::value_or_2(&raw const (*this).nanosecond, &mut 0),
            ) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_range_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<22>(
                                Isolate::factory(isolate),
                                rt::literal(b"Invalid time provided\0"),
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
                return Maybe::<PartialTime>::from_null_maybe_type(NULL_MAYBE);
            }
            if (*this).hour.base.base.base.base.base.has_value() {
                partial.hour =
                    optional::<u8>::from_v(cast_integral_double_u8(*optional::<f64>::value_mut(&raw mut (*this).hour)));
            }
            if (*this).minute.base.base.base.base.base.has_value() {
                partial.minute = optional::<u8>::from_v(cast_integral_double_u8(*optional::<f64>::value_mut(
                    &raw mut (*this).minute,
                )));
            }
            if (*this).second.base.base.base.base.base.has_value() {
                partial.second = optional::<u8>::from_v(cast_integral_double_u8(*optional::<f64>::value_mut(
                    &raw mut (*this).second,
                )));
            }
            if (*this).millisecond.base.base.base.base.base.has_value() {
                partial.millisecond = optional::<u16>::from_v(cast_integral_double_u16(*optional::<f64>::value_mut(
                    &raw mut (*this).millisecond,
                )));
            }
            if (*this).microsecond.base.base.base.base.base.has_value() {
                partial.microsecond = optional::<u16>::from_v(cast_integral_double_u16(*optional::<f64>::value_mut(
                    &raw mut (*this).microsecond,
                )));
            }
            if (*this).nanosecond.base.base.base.base.base.has_value() {
                partial.nanosecond = optional::<u16>::from_v(cast_integral_double_u16(*optional::<f64>::value_mut(
                    &raw mut (*this).nanosecond,
                )));
            }
        }
        just_3::<PartialTime>(&raw const partial)
    }
}

pub unsafe fn get_partial_time_from_rust<T: Copy>(rust_object: *mut CppGCManagedPtr<T>) -> PartialTime
where
    T: Hour + Minute + Second + Millisecond + Microsecond + Nanosecond,
{
    PartialTime {
        hour: optional::<u8>::from_v(<T as Hour>::hour(CppGCManagedPtr::<T>::arrow(rust_object))),
        minute: optional::<u8>::from_v(<T as Minute>::minute(CppGCManagedPtr::<T>::arrow(rust_object))),
        second: optional::<u8>::from_v(<T as Second>::second(CppGCManagedPtr::<T>::arrow(rust_object))),
        millisecond: optional::<u16>::from_v(<T as Millisecond>::millisecond(CppGCManagedPtr::<T>::arrow(rust_object))),
        microsecond: optional::<u16>::from_v(<T as Microsecond>::microsecond(CppGCManagedPtr::<T>::arrow(rust_object))),
        nanosecond: optional::<u16>::from_v(<T as Nanosecond>::nanosecond(CppGCManagedPtr::<T>::arrow(rust_object))),
    }
}

/// These can eventually be replaced with methods upstream
pub unsafe fn get_partial_time(plain_time: DirectHandle<JSTemporalPlainTime>) -> PartialTime {
    rt::scoped!(
        CppGCManagedPtr<PlainTime>,
        rust_object = JSTemporalPlainTime::wrapped_rust(plain_time.arrow().arrow().arrow())
    );
    get_partial_time_from_rust::<PlainTime>(&raw mut rust_object)
}

pub unsafe fn get_partial_time_js_temporal_plain_date_time(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> PartialTime {
    rt::scoped!(
        CppGCManagedPtr<PlainDateTime>,
        rust_object = JSTemporalPlainDateTime::wrapped_rust(date_time.arrow().arrow().arrow())
    );
    get_partial_time_from_rust::<PlainDateTime>(&raw mut rust_object)
}

pub unsafe fn get_partial_time_js_temporal_zoned_date_time(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> PartialTime {
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        rust_object = JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.arrow().arrow().arrow())
    );
    get_partial_time_from_rust::<ZonedDateTime>(&raw mut rust_object)
}

pub unsafe fn get_partial_date_from_rust<T: Copy>(rust_object: *mut CppGCManagedPtr<T>) -> PartialDate where T: Year + Month + Day + crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar{
    PartialDate { year: optional::<i32>::from_v(<T as Year>::year(CppGCManagedPtr::<T>::arrow(rust_object))), month: optional::<u8>::from_v(<T as Month>::month(CppGCManagedPtr::<T>::arrow(rust_object))), month_code: basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }, day: optional::<u8>::from_v(<T as Day>::day(CppGCManagedPtr::<T>::arrow(rust_object))), era: basic_string_view::<i8, CharTraitsI8> { __data: rt::EMPTY.as_ptr(), __size: 0, _of: std::marker::PhantomData }, era_year: optional::<i32>::from_nullopt_t_nullopt_t(NULLOPT), calendar: Calendar::kind(<T as crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar>::calendar(CppGCManagedPtr::<T>::arrow(rust_object))) }
}

pub unsafe fn get_partial_date(plain_date: DirectHandle<JSTemporalPlainDate>) -> PartialDate {
    rt::scoped!(
        CppGCManagedPtr<PlainDate>,
        rust_object = JSTemporalPlainDate::wrapped_rust(plain_date.arrow().arrow().arrow())
    );
    get_partial_date_from_rust::<PlainDate>(&raw mut rust_object)
}

pub unsafe fn get_partial_date_js_temporal_plain_date_time(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> PartialDate {
    rt::scoped!(
        CppGCManagedPtr<PlainDateTime>,
        rust_object = JSTemporalPlainDateTime::wrapped_rust(date_time.arrow().arrow().arrow())
    );
    get_partial_date_from_rust::<PlainDateTime>(&raw mut rust_object)
}

pub unsafe fn get_partial_date_js_temporal_zoned_date_time(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> PartialDate {
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        rust_object = JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.arrow().arrow().arrow())
    );
    get_partial_date_from_rust::<ZonedDateTime>(&raw mut rust_object)
}

pub unsafe fn get_partial_date_time(plain_date: DirectHandle<JSTemporalPlainDate>) -> PartialDateTime {
    rt::scoped!(
        CppGCManagedPtr<PlainDate>,
        rust_object = JSTemporalPlainDate::wrapped_rust(plain_date.arrow().arrow().arrow())
    );
    PartialDateTime {
        date: get_partial_date_from_rust::<PlainDate>(&raw mut rust_object),
        time: *NULL_PARTIAL_TIME.p(),
    }
}

pub unsafe fn get_partial_date_time_js_temporal_plain_date_time(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> PartialDateTime {
    rt::scoped!(
        CppGCManagedPtr<PlainDateTime>,
        rust_object = JSTemporalPlainDateTime::wrapped_rust(date_time.arrow().arrow().arrow())
    );
    PartialDateTime {
        date: get_partial_date_from_rust::<PlainDateTime>(&raw mut rust_object),
        time: get_partial_time_from_rust::<PlainDateTime>(&raw mut rust_object),
    }
}

pub unsafe fn get_partial_date_time_js_temporal_zoned_date_time(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> PartialDateTime {
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        rust_object = JSTemporalZonedDateTime::wrapped_rust(zoned_date_time.arrow().arrow().arrow())
    );
    PartialDateTime {
        date: get_partial_date_from_rust::<ZonedDateTime>(&raw mut rust_object),
        time: get_partial_time_from_rust::<ZonedDateTime>(&raw mut rust_object),
    }
}

/// Helper for to_temporal_partial_duration_record
/// Maybe<std::optional> since the Maybe handles errors and the optional handles
/// missing fields
pub unsafe fn get_single_duration_field(
    isolate: *mut Isolate,
    duration_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
) -> Maybe<optional<f64>> {
    let mut val = DirectHandle::<Object>::new();
    //  Let val be ? Get(temporalDurationLike, fieldName).
    if !JSReceiver::get_property(isolate, duration_like, DirectHandle::<Name>::from_direct_handle(field_name))
        .to_direct_handle(&raw mut val)
    {
        return Maybe::<optional<f64>>::from_null_maybe_type_f64_optional(NULL_MAYBE);
    }
    // c. If val is not undefined, then
    if is_undefined_object(val.deref_object()) {
        just_move::<optional<f64>>(optional::<f64>::from_nullopt_t_f64(NULLOPT))
    } else {
        let mut field = 0.0f64;
        // 5. If val is not undefined, set result.[[val]] to
        // ?to_integer_if_integral(val).
        if !Maybe::<f64>::to(&to_integer_if_integral(isolate, val), &raw mut field) {
            return Maybe::<optional<f64>>::from_null_maybe_type_f64_optional(NULL_MAYBE);
        }
        just_move::<optional<f64>>(optional::<f64>::from_v_ref(field))
    }
}

/// get_single_duration_field, but also casts into an integer, erroring if out of
/// range.
///
/// Can be removed once https://github.com/boa-dev/temporal/issues/189 has been
/// fixed.
pub unsafe fn get_single_duration_field_integer(
    isolate: *mut Isolate,
    duration_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
) -> Maybe<optional<isize>> {
    let mut ret_opt = optional::<f64>::new_f64();
    if !Maybe::<optional<f64>>::to_ptr(&get_single_duration_field(isolate, duration_like, field_name), &raw mut ret_opt)
    {
        return Maybe::<optional<isize>>::from_null_maybe_type_isize_optional(NULL_MAYBE);
    }
    if ret_opt.base.base.base.base.base.has_value() {
        let ret_ = *optional::<f64>::value_mut(&raw mut ret_opt);
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(ret_)
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<29>(
                            Isolate::factory(isolate),
                            rt::literal(b"Duration field out of range.\0"),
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
            return Maybe::<optional<isize>>::from_null_maybe_type_isize_optional(NULL_MAYBE);
        }
        just_move::<optional<isize>>(optional::<isize>::from_v(rt::f64_to_isize(ret_)))
    } else {
        just_move::<optional<isize>>(optional::<isize>::from_nullopt_t_isize(NULLOPT))
    }
}

pub unsafe fn to_offset_string_plain(p0: *mut Maybe<basic_string<i8>>, p1: *mut Isolate, p2: usize) {
    to_offset_string(p0, p1, rt::same_bytes(p2))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tooffsetstring
pub unsafe fn to_offset_string(
    ret: *mut Maybe<basic_string<i8>>,
    isolate: *mut Isolate,
    argument: DirectHandle<Object>,
) {
    // 1. Let offset be ?ToPrimitive(argument, string).
    let mut offset_prim = DirectHandle::<Object>::new();
    if is_js_receiver(argument.deref_object()) {
        if !JSReceiver::to_primitive_direct_handle(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(argument),
            ToPrimitiveHint::String,
        )
        .to(&raw mut offset_prim)
        {
            Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
    } else {
        offset_prim = argument;
    }
    // 2. If offset is not a String, throw a TypeError exception.
    if !is_string(offset_prim.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<23>(
                        Isolate::factory(isolate),
                        rt::literal(b"Offset must be string.\0"),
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
        Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
        return;
    }
    // 3. Perform ?ParseDateTimeUTCOffset(offset).
    let offset_str = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(offset_prim);
    rt::object!(basic_string<i8>, offset = String::to_std_string(offset_str.arrow().arrow().arrow()));
    // TODO(manishearth) this has a minor unnecessary cost of allocating a
    // TimeZone, but it can be obviated once
    // https://github.com/boa-dev/temporal/issues/330 is fixed.
    if Maybe::<TimeZone>::is_empty_2(&extract_rust_result_time_zone(
        isolate,
        &mut TimeZone::try_from_offset_str(<basic_string<i8>>::to_string_view(offset)),
    )) {
        Maybe::<basic_string<i8>>::construct_from_null_maybe_type(ret, NULL_MAYBE);
        return;
    }
    just_move_2::<basic_string<i8>>(ret, offset);
}

pub unsafe fn to_temporal_time_zone_identifier(
    isolate: *mut Isolate,
    tz_like: DirectHandle<Object>,
) -> Maybe<TimeZone> {
    // 1. If temporalTimeZoneLike is an Object, then
    // a. If temporalTimeZoneLike has an [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    if heap_object::is_js_temporal_zoned_date_time(tz_like.deref_object()) {
        // i. Return temporalTimeZoneLike.[[TimeZone]].
        return just_move_4::<TimeZone>(&mut ZonedDateTime::timezone(CppGCManagedPtr::<ZonedDateTime>::arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                cast::<DirectHandle<Object>, DirectHandle<JSTemporalZonedDateTime>, JSTemporalZonedDateTime, Object>(
                    tz_like,
                )
                .arrow()
                .arrow()
                .arrow(),
            ))
            .0,
        )));
    }
    // 2. If temporalTimeZoneLike is not a String, throw a TypeError exception.
    if !is_string(tz_like.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<50>(
                        Isolate::factory(isolate),
                        rt::literal(b"Time zone must be string or ZonedDateTime object.\0"),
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
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    let str_ = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(tz_like);
    rt::object!(basic_string<i8>, std_str = String::to_std_string(str_.arrow().arrow().arrow()));
    extract_rust_result_time_zone(
        isolate,
        &mut TimeZone::try_from_str_with_provider(<basic_string<i8>>::to_string_view(std_str), time_zone_provider()),
    )
}

pub unsafe fn to_temporal_time_zone_identifier_plain(p0: *mut Isolate, p1: usize) -> Maybe<TimeZone> {
    to_temporal_time_zone_identifier(p0, rt::same_bytes(p1))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalpartialdurationrecord
pub unsafe fn to_temporal_partial_duration_record(
    isolate: *mut Isolate,
    duration_like_obj: DirectHandle<Object>,
) -> Maybe<PartialDuration> {
    let factory = Isolate::factory(isolate);
    // 1. If temporalDurationLike is not an Object, then
    if !is_js_receiver(duration_like_obj.deref_object()) {
        // a. Throw a TypeError exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<25>(
                        Isolate::factory(isolate),
                        rt::literal(b"Must provide a duration.\0"),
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
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    let duration_like = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(duration_like_obj);
    // 2. Let result be a new partial Duration Record with each field set to
    // undefined.
    let mut result = PartialDuration {
        years: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        months: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        weeks: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        days: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        hours: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        minutes: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        seconds: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        milliseconds: optional::<isize>::from_nullopt_t_isize(NULLOPT),
        microseconds: optional::<f64>::from_nullopt_t_f64(NULLOPT),
        nanoseconds: optional::<f64>::from_nullopt_t_f64(NULLOPT),
    };
    // Steps 3-14: get each field in alphabetical order

    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::days_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ),
        &raw mut result.days,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::hours_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ),
        &raw mut result.hours,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_duration_field(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::microseconds_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        ),
        &raw mut result.microseconds,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::milliseconds_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        ),
        &raw mut result.milliseconds,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::minutes_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ),
        &raw mut result.minutes,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::months_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ),
        &raw mut result.months,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_duration_field(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::nanoseconds_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
        ),
        &raw mut result.nanoseconds,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::seconds_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ),
        &raw mut result.seconds,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::weeks_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ),
        &raw mut result.weeks,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    if !Maybe::<optional<isize>>::to_ptr(
        &get_single_duration_field_integer(
            isolate,
            duration_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::years_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
        ),
        &raw mut result.years,
    ) {
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    // 24. If years is undefined, and months is undefined, and weeks is undefined,
    // and days is undefined, and hours is undefined, and minutes is undefined,
    // and seconds is undefined, and milliseconds is undefined, and microseconds
    // is undefined, and nanoseconds is undefined, throw a type_error exception.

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
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<43>(
                        Isolate::factory(isolate),
                        rt::literal(b"Did not provide any valid Duration fields.\0"),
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
        return {
            rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
            *v
        };
    }
    just_4::<PartialDuration>(&raw const result)
}

/// Helper for to_temporal_time_record
/// Maybe<std::optional> since the Maybe handles errors and the optional handles
/// missing fields
pub unsafe fn get_single_time_record_field(
    isolate: *mut Isolate,
    time_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: *mut bool,
) -> Maybe<optional<f64>> {
    let mut val = DirectHandle::<Object>::new();
    //  Let v be ?Get(temporalTimeLike, field_name).
    if !JSReceiver::get_property(isolate, time_like, DirectHandle::<Name>::from_direct_handle(field_name))
        .to_direct_handle(&raw mut val)
    {
        return Maybe::<optional<f64>>::from_null_maybe_type_f64_optional(NULL_MAYBE);
    }
    // If val is not undefined, then
    if !is_undefined_object(val.deref_object()) {
        let mut field = 0.0f64;
        // 5. a. Set result.[[Hour]] to ?ToIntegerWithTruncation(hour).
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, val), &raw mut field) {
            return Maybe::<optional<f64>>::from_null_maybe_type_f64_optional(NULL_MAYBE);
        }
        // b. Set any to true.
        *any = true;
        just_move::<optional<f64>>(optional::<f64>::from_v_ref(field))
    } else {
        just_move::<optional<f64>>(optional::<f64>::from_nullopt_t_f64(NULLOPT))
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-ispartialtemporalobject
pub unsafe fn is_partial_temporal_object(isolate: *mut Isolate, value: DirectHandle<Object>) -> Maybe<bool> {
    // 1. If value is not an Object, return false.
    if !is_heap_object(value.deref_object()) {
        return just_move::<bool>(false);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value.deref_object()).arrow())
            .arrow(),
    );
    if !instance_type::is_js_receiver(instance_type) {
        return just_move::<bool>(false);
    }
    let value_recvr = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(value);
    // 2. If value has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalTime]], [[InitializedTemporalYearMonth]], or
    // [[InitializedTemporalZonedDateTime]] internal slot, return false.
    if is_js_temporal_plain_date(instance_type)
        || is_js_temporal_plain_date_time(instance_type)
        || is_js_temporal_plain_month_day(instance_type)
        || is_js_temporal_plain_time(instance_type)
        || is_js_temporal_plain_year_month(instance_type)
        || is_js_temporal_zoned_date_time(instance_type)
    {
        return just_move::<bool>(false);
    }
    // 3. Let calendarProperty be ? Get(value, "calendar").
    let mut cal = DirectHandle::<Object>::new();
    assign_return_on_exception_2!(
        &raw mut cal,
        JSReceiver::get_property(
            isolate,
            value_recvr,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::calendar_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
    // 4. If calendarProperty is not undefined, return false.
    if !is_undefined_object(cal.deref_object()) {
        return just_move::<bool>(false);
    }
    // 5. Let timeZoneProperty be ? Get(value, "timeZone").
    let mut tz = DirectHandle::<Object>::new();
    assign_return_on_exception_2!(
        &raw mut tz,
        JSReceiver::get_property(
            isolate,
            value_recvr,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ))
        )
    );
    // 6. If timeZoneProperty is not undefined, return false.
    if !is_undefined_object(tz.deref_object()) {
        return just_move::<bool>(false);
    }
    // 7. return true
    just_move::<bool>(true)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltimerecord
pub unsafe fn to_temporal_time_record(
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
    let mut result: TimeRecord = if matches!(completeness, Completeness::Partial) {
        TimeRecord {
            hour: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            minute: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            second: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            millisecond: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            microsecond: optional::<f64>::from_nullopt_t_f64(NULLOPT),
            nanosecond: optional::<f64>::from_nullopt_t_f64(NULLOPT),
        }
    } else {
        TimeRecord {
            hour: optional::<f64>::from_v_i32(0),
            minute: optional::<f64>::from_v_i32(0),
            second: optional::<f64>::from_v_i32(0),
            millisecond: optional::<f64>::from_v_i32(0),
            microsecond: optional::<f64>::from_v_i32(0),
            nanosecond: optional::<f64>::from_v_i32(0),
        }
    };
    let mut any = false;
    // Steps 3-14: get each field in alphabetical order

    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_time_record_field(
            isolate,
            time_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::hour_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            &raw mut any,
        ),
        &raw mut result.hour,
    ) {
        return Maybe::<TimeRecord>::from_null_maybe_type(NULL_MAYBE);
    }
    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_time_record_field(
            isolate,
            time_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::microsecond_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            &raw mut any,
        ),
        &raw mut result.microsecond,
    ) {
        return Maybe::<TimeRecord>::from_null_maybe_type(NULL_MAYBE);
    }
    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_time_record_field(
            isolate,
            time_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::millisecond_string::<
                Isolate,
            >(factory as *mut FactoryBase<Factory>)),
            &raw mut any,
        ),
        &raw mut result.millisecond,
    ) {
        return Maybe::<TimeRecord>::from_null_maybe_type(NULL_MAYBE);
    }
    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_time_record_field(
            isolate,
            time_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::minute_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            &raw mut any,
        ),
        &raw mut result.minute,
    ) {
        return Maybe::<TimeRecord>::from_null_maybe_type(NULL_MAYBE);
    }
    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_time_record_field(
            isolate,
            time_like,
            DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::nanosecond_string::<Isolate>(factory as *mut FactoryBase<Factory>),
            ),
            &raw mut any,
        ),
        &raw mut result.nanosecond,
    ) {
        return Maybe::<TimeRecord>::from_null_maybe_type(NULL_MAYBE);
    }
    if !Maybe::<optional<f64>>::to_ptr(
        &get_single_time_record_field(
            isolate,
            time_like,
            DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::second_string::<Isolate>(
                factory as *mut FactoryBase<Factory>,
            )),
            &raw mut any,
        ),
        &raw mut result.second,
    ) {
        return Maybe::<TimeRecord>::from_null_maybe_type(NULL_MAYBE);
    }
    if !any {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<38>(
                        Isolate::factory(isolate),
                        rt::literal(b"Must specify at least one time field.\0"),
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
        return Maybe::<TimeRecord>::from_null_maybe_type(NULL_MAYBE);
    }
    just_3::<TimeRecord>(&raw const result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateRecord {
    pub year: optional<f64>,
    pub month: optional<f64>,
    pub month_code: OptionalStringBasicString,
    pub day: optional<f64>,
    pub era: OptionalStringBasicString,
    pub era_year: optional<f64>,
    pub calendar: AnyCalendarKind,
}

impl DateRecord {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).year = optional::<f64>::new_f64();
        (*this).month = optional::<f64>::new_f64();
        (*this).month_code = OptionalStringBasicString::new();
        (*this).day = optional::<f64>::new_f64();
        (*this).era = OptionalStringBasicString::new();
        (*this).era_year = optional::<f64>::new_f64();
        (*this).calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        OptionalStringBasicString::construct_move_string(&raw mut (*this).month_code, &raw mut (*p1).month_code);
        (*this).day = (*p1).day;
        OptionalStringBasicString::construct_move_string(&raw mut (*this).era, &raw mut (*p1).era);
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).year = (*p1).year;
        (*this).month = (*p1).month;
        OptionalStringBasicString::assign_move(&raw mut (*this).month_code, &raw mut (*p1).month_code);
        (*this).day = (*p1).day;
        OptionalStringBasicString::assign_move(&raw mut (*this).era, &raw mut (*p1).era);
        (*this).era_year = (*p1).era_year;
        (*this).calendar = (*p1).calendar;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalStringBasicString::destroy(&raw mut (*this).era);
        OptionalStringBasicString::destroy(&raw mut (*this).month_code);
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    ///
    /// N.B. The spec implicitly assumes all fields are set; however
    /// we plan to call this in contexts where they are not (e.g. during
    /// .with(). Fortunately, )
    pub unsafe fn regulate(this: *mut Self, isolate: *mut Isolate, overflow: ArithmeticOverflow) -> Maybe<PartialDate> {
        let mut partial = *NULL_PARTIAL_DATE.p();
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).month_code.base.base.base.base.base) {
            partial.month_code =
                <basic_string<i8>>::to_string_view(OptionalStringBasicString::value_mut(&raw mut (*this).month_code));
        }
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).era.base.base.base.base.base) {
            partial.era =
                <basic_string<i8>>::to_string_view(OptionalStringBasicString::value_mut(&raw mut (*this).era));
        }
        partial.calendar = (*this).calendar;
        // 1. If overflow is constrain, then
        if overflow.to_arithmetic_overflow_value() == ArithmeticOverflow::CONSTRAIN {
            if (*this).year.base.base.base.base.base.has_value() {
                partial.year = optional::<i32>::from_v(clamp_integral_double_to_range_i32(
                    *optional::<f64>::value_mut(&raw mut (*this).year),
                ));
            }
            if (*this).month.base.base.base.base.base.has_value() {
                optional::<u8>::assign_v_u8(
                    &raw mut partial.month,
                    clamp_integral_double_to_range_i8(*optional::<f64>::value_mut(&raw mut (*this).month)),
                );
            }
            if (*this).day.base.base.base.base.base.has_value() {
                optional::<u8>::assign_v_u8(
                    &raw mut partial.day,
                    clamp_integral_double_to_range_i8(*optional::<f64>::value_mut(&raw mut (*this).day)),
                );
            }
            if (*this).era_year.base.base.base.base.base.has_value() {
                partial.era_year = optional::<i32>::from_v(clamp_integral_double_to_range_i32(
                    *optional::<f64>::value_mut(&raw mut (*this).era_year),
                ));
            }
        } else {
            if (*this).year.base.base.base.base.base.has_value() {
                let mut result: i32 = 0;
                if !Maybe::<i32>::to(
                    &check_double_in_range::<i32, DstRangeRelationToSrcRangeImpl<i32, f64>>(
                        isolate,
                        *optional::<f64>::value_mut(&raw mut (*this).year),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<PartialDate>::from_null_maybe_type(NULL_MAYBE);
                }
                partial.year = optional::<i32>::from_v_ref(result);
            }
            if (*this).month.base.base.base.base.base.has_value() {
                let mut result: u8 = 0;
                if !Maybe::<u8>::to(
                    &check_double_in_range::<u8, DstRangeRelationToSrcRangeImplUnsigned<u8, f64>>(
                        isolate,
                        *optional::<f64>::value_mut(&raw mut (*this).month),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<PartialDate>::from_null_maybe_type(NULL_MAYBE);
                }
                partial.month = optional::<u8>::from_v_ref(result);
            }
            if (*this).day.base.base.base.base.base.has_value() {
                let mut result: u8 = 0;
                if !Maybe::<u8>::to(
                    &check_double_in_range::<u8, DstRangeRelationToSrcRangeImplUnsigned<u8, f64>>(
                        isolate,
                        *optional::<f64>::value_mut(&raw mut (*this).day),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<PartialDate>::from_null_maybe_type(NULL_MAYBE);
                }
                partial.day = optional::<u8>::from_v_ref(result);
            }
            if (*this).era_year.base.base.base.base.base.has_value() {
                let mut result: i32 = 0;
                if !Maybe::<i32>::to(
                    &check_double_in_range::<i32, DstRangeRelationToSrcRangeImpl<i32, f64>>(
                        isolate,
                        *optional::<f64>::value_mut(&raw mut (*this).era_year),
                    ),
                    &raw mut result,
                ) {
                    return Maybe::<PartialDate>::from_null_maybe_type(NULL_MAYBE);
                }
                partial.era_year = optional::<i32>::from_v_ref(result);
            }
        }
        just_3::<PartialDate>(&raw const partial)
    }
}

/// Returned by prepare_calendar_fields
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombinedRecord {
    pub date: DateRecord,
    pub time: TimeRecord,
    pub offset: OptionalStringBasicString,
    pub time_zone: optional<TimeZone>,
}

impl CombinedRecord {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DateRecord::construct(&raw mut (*this).date);
        (*this).time = TimeRecord::new();
        (*this).offset = OptionalStringBasicString::new();
        (*this).time_zone = optional::<TimeZone>::new();
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        DateRecord::construct_move(&raw mut (*this).date, &raw mut (*p1).date);
        (*this).time = (*p1).time;
        OptionalStringBasicString::construct_move_string(&raw mut (*this).offset, &raw mut (*p1).offset);
        (*this).time_zone = (*p1).time_zone;
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        DateRecord::assign_move(&raw mut (*this).date, &raw mut (*p1).date);
        (*this).time = (*p1).time;
        OptionalStringBasicString::assign_move(&raw mut (*this).offset, &raw mut (*p1).offset);
        (*this).time_zone = (*p1).time_zone;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        OptionalStringBasicString::destroy(&raw mut (*this).offset);
        DateRecord::destroy(&raw mut (*this).date);
    }
}

impl Construct for CombinedRecord {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { CombinedRecord::construct(this) }
}

impl ConstructCopy<*mut CombinedRecord, 0, (), (), (), (), (), (), (), (), (), (), 0> for CombinedRecord {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { CombinedRecord::construct_move(this, p1) }
}

impl AssignMove<*mut CombinedRecord, (), ()> for CombinedRecord {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { CombinedRecord::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for CombinedRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CombinedRecord::destroy(this) }
}

impl rt::Destroy for CombinedRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut CombinedRecord) { CombinedRecord::destroy(this) }
}

pub trait Regulate<Ret>: Sized {
    unsafe fn regulate(this: *mut CombinedRecord, isolate: *mut Isolate, overflow: ArithmeticOverflow) -> Maybe<Ret>;
}

impl CombinedRecord {
    pub unsafe fn regulate(this: *mut Self, isolate: *mut Isolate, overflow: ArithmeticOverflow) -> Maybe<PartialDate> {
        DateRecord::regulate(&raw mut (*this).date, isolate, overflow)
    }
}

impl Regulate<PartialDate> for CombinedRecord {
    #[inline(always)]
    unsafe fn regulate(this: *mut Self, isolate: *mut Isolate, overflow: ArithmeticOverflow) -> Maybe<PartialDate> {
        CombinedRecord::regulate(this, isolate, overflow)
    }
}

impl CombinedRecord {
    pub unsafe fn regulate_partial_time(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: ArithmeticOverflow,
    ) -> Maybe<PartialTime> {
        TimeRecord::regulate(&raw mut (*this).time, isolate, overflow)
    }

    pub unsafe fn regulate_partial_date_time(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: ArithmeticOverflow,
    ) -> Maybe<PartialDateTime> {
        let mut regulated_date = *NULL_PARTIAL_DATE.p();
        if !Maybe::<PartialDate>::to_ptr(
            &DateRecord::regulate(&raw mut (*this).date, isolate, overflow),
            &raw mut regulated_date,
        ) {
            return Maybe::<PartialDateTime>::from_null_maybe_type(NULL_MAYBE);
        }
        let mut regulated_time = *NULL_PARTIAL_TIME.p();
        if !Maybe::<PartialTime>::to_ptr_2(
            &TimeRecord::regulate(&raw mut (*this).time, isolate, overflow),
            &raw mut regulated_time,
        ) {
            return Maybe::<PartialDateTime>::from_null_maybe_type(NULL_MAYBE);
        }
        just_move_4::<PartialDateTime>(&mut PartialDateTime { date: regulated_date, time: regulated_time })
    }
}

impl Regulate<PartialDateTime> for CombinedRecord {
    #[inline(always)]
    unsafe fn regulate(this: *mut Self, isolate: *mut Isolate, overflow: ArithmeticOverflow) -> Maybe<PartialDateTime> {
        CombinedRecord::regulate_partial_date_time(this, isolate, overflow)
    }
}

impl CombinedRecord {
    pub unsafe fn regulate_partial_zoned_date_time(
        this: *mut Self,
        isolate: *mut Isolate,
        overflow: ArithmeticOverflow,
    ) -> Maybe<PartialZonedDateTime> {
        let mut regulated_date = *NULL_PARTIAL_DATE.p();
        if !Maybe::<PartialDate>::to_ptr(
            &DateRecord::regulate(&raw mut (*this).date, isolate, overflow),
            &raw mut regulated_date,
        ) {
            return {
                rt::local!(v = Maybe::<PartialZonedDateTime>::construct_from_null_maybe_type(NULL_MAYBE));
                *v
            };
        }
        let mut regulated_time = *NULL_PARTIAL_TIME.p();
        if !Maybe::<PartialTime>::to_ptr_2(
            &TimeRecord::regulate(&raw mut (*this).time, isolate, overflow),
            &raw mut regulated_time,
        ) {
            return {
                rt::local!(v = Maybe::<PartialZonedDateTime>::construct_from_null_maybe_type(NULL_MAYBE));
                *v
            };
        }
        let mut record = PartialZonedDateTime {
            date: regulated_date,
            time: regulated_time,
            offset: OptionalStringView::from_nullopt_t(NULLOPT),
            timezone: optional::<TimeZone>::from_nullopt_t(NULLOPT),
        };
        if OptionalStorageBaseTimeZone::has_value_3(&raw const (*this).time_zone.base.base.base.base.base) {
            optional::<TimeZone>::assign_v_2(
                &raw mut record.timezone,
                optional::<TimeZone>::value_mut_2(&raw mut (*this).time_zone),
            );
        }
        if OptionalStorageBaseStringBasicString::has_value_2(&raw const (*this).offset.base.base.base.base.base) {
            OptionalStringView::assign_v_string_view_string_ref(
                &raw mut record.offset,
                OptionalStringBasicString::value_mut(&raw mut (*this).offset),
            );
        }
        just_4::<PartialZonedDateTime>(&raw const record)
    }
}

pub type CalendarFieldsFlag = u8;
pub mod calendar_fields_flag {
    pub const DAY: u8 = 1 << 0;
    /// Month and MonthCode
    pub const MONTH_FIELDS: u8 = 1 << 1;
    /// year, era, eraYear
    pub const YEAR_FIELDS: u8 = 1 << 2;
    /// hour, minute, second, millisecond, microsecont, nanosecond
    pub const TIME_FIELDS: u8 = 1 << 3;
    pub const OFFSET: u8 = 1 << 4;
    pub const TIME_ZONE: u8 = 1 << 5;
}

#[inline]
pub unsafe fn bitor(lhs: CalendarFieldsFlag, rhs: CalendarFieldsFlag) -> FlagsBytecodeGraphBuilderFlag {
    flags::bitor::<CalendarFieldsFlag, u8>(FlagsBytecodeGraphBuilderFlag::from_flag(lhs), rhs)
}

pub const ALL_DATE_FLAGS: FlagsBytecodeGraphBuilderFlag =
    FlagsBytecodeGraphBuilderFlag { mask: 7, _of: std::marker::PhantomData };

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequiredFields {
    None,
    Partial,
    TimeZone,
}

/// A single run of the prepare_calendar_fields iteration (Step 9, substeps a-c,
/// NOT d) Returns whether or not the field was found. Does not handle the case
/// when the field is not found.
pub unsafe fn get_single_calendar_field<OutType: Copy>(
    isolate: *mut Isolate,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: *mut bool,
    output: *mut OutType,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> Maybe<OutType>>,
) -> Maybe<bool>
where
    Maybe<OutType>: MoveTo<OutType>,
{
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object>::new();
    assign_return_on_exception_2!(
        &raw mut value,
        JSReceiver::get_property(isolate, fields, DirectHandle::<Name>::from_direct_handle(field_name))
    );
    // c. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // i. Set any to true.
        *any = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if !<Maybe<OutType> as MoveTo<OutType>>::move_to(
            &mut rt::known(conversion_func)(isolate, rt::same_bytes(value)),
            output,
        ) {
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        return just_move::<bool>(true);
    }
    just_move::<bool>(false)
}

pub unsafe fn get_single_calendar_field_string(
    isolate: *mut Isolate,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: *mut bool,
    output: *mut basic_string<i8>,
    conversion_func: Option<unsafe fn(*mut Maybe<basic_string<i8>>, *mut Isolate, usize)>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object>::new();
    assign_return_on_exception_2!(
        &raw mut value,
        JSReceiver::get_property(isolate, fields, DirectHandle::<Name>::from_direct_handle(field_name))
    );
    // c. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // i. Set any to true.
        *any = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if {
            rt::temp!(t, Maybe<basic_string<i8>>);
            rt::known(conversion_func)(t.p(), isolate, rt::same_bytes(value));
            !Maybe::<basic_string<i8>>::move_to(t.live(), output)
        } {
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        return just_move::<bool>(true);
    }
    just_move::<bool>(false)
}

/// Same as above but for DirectHandles
pub unsafe fn get_single_calendar_field_string_2(
    isolate: *mut Isolate,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: *mut bool,
    output: *mut DirectHandle<String>,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> MaybeDirectHandle<String>>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object>::new();
    assign_return_on_exception_2!(
        &raw mut value,
        JSReceiver::get_property(isolate, fields, DirectHandle::<Name>::from_direct_handle(field_name))
    );
    // c. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // i. Set any to true.
        *any = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        assign_return_on_exception_3!(output, rt::known(conversion_func)(isolate, rt::same_bytes(value)));
        return just_move::<bool>(true);
    }
    just_move::<bool>(false)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-preparecalendarfields
pub unsafe fn prepare_calendar_fields(
    ret: *mut Maybe<CombinedRecord>,
    isolate: *mut Isolate,
    kind: AnyCalendarKind,
    fields: DirectHandle<JSReceiver>,
    which_fields: FlagsBytecodeGraphBuilderFlag,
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
    let calendar_uses_eras = kind.to_any_calendar_kind_value() != AnyCalendarKind::ISO
        && kind.to_any_calendar_kind_value() != AnyCalendarKind::CHINESE
        && kind.to_any_calendar_kind_value() != AnyCalendarKind::DANGI;
    // 6. Let result be a Calendar Fields Record with all fields equal to unset.
    rt::object!(result = CombinedRecord::construct());
    // This is not explicitly specced, but CombinedRecord contains the calendar
    // kind unlike the spec, and no caller of prepare_calendar_fields does anything
    // other than pair `fields` with `calendar` when passing to subsequent
    // algorithms.
    (*result).date.calendar = kind;
    // 7. Let any be false.
    let mut any = false;
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::DAY).to_u8() != 0 {
        let mut day = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::day_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                &raw mut any,
                &raw mut day,
                Some(to_positive_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).date.day = optional::<f64>::from_v_ref(day);
        }
    }
    if calendar_uses_eras
        && bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::YEAR_FIELDS).to_u8() != 0
    {
        let mut era = DirectHandle::<String>::new();
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field_string_2(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::era_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                &raw mut any,
                &raw mut era,
                Some(Object::to_string_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            {
                rt::temp!(t, basic_string<i8>);
                String::to_std_string(t.p(), era.arrow().arrow().arrow());
                OptionalStringBasicString::assign_v_string::<*mut basic_string<i8>>(
                    &raw mut (*result).date.era,
                    t.live(),
                );
            }
        }
    }
    if calendar_uses_eras
        && bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::YEAR_FIELDS).to_u8() != 0
    {
        let mut era_year = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::era_year_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                &raw mut any,
                &raw mut era_year,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).date.era_year = optional::<f64>::from_v_ref(era_year);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::TIME_FIELDS).to_u8() != 0 {
        let mut hour = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::hour_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut hour,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).time.hour = optional::<f64>::from_v_ref(hour);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::TIME_FIELDS).to_u8() != 0 {
        let mut microsecond = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::microsecond_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                &raw mut any,
                &raw mut microsecond,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).time.microsecond = optional::<f64>::from_v_ref(microsecond);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::TIME_FIELDS).to_u8() != 0 {
        let mut millisecond = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::millisecond_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                &raw mut any,
                &raw mut millisecond,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).time.millisecond = optional::<f64>::from_v_ref(millisecond);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::TIME_FIELDS).to_u8() != 0 {
        let mut minute = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::minute_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut minute,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).time.minute = optional::<f64>::from_v_ref(minute);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::MONTH_FIELDS).to_u8() != 0 {
        let mut month = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::month_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut month,
                Some(to_positive_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).date.month = optional::<f64>::from_v_ref(month);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::MONTH_FIELDS).to_u8() != 0 {
        rt::object!(basic_string<i8>, month_code = <basic_string<i8>>::construct());
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field_string(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::month_code_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                &raw mut any,
                month_code,
                Some(to_month_code_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            OptionalStringBasicString::assign_v_string::<*mut basic_string<i8>>(
                &raw mut (*result).date.month_code,
                month_code,
            );
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::TIME_FIELDS).to_u8() != 0 {
        let mut nanosecond = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::nanosecond_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                &raw mut any,
                &raw mut nanosecond,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).time.nanosecond = optional::<f64>::from_v_ref(nanosecond);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::OFFSET).to_u8() != 0 {
        rt::object!(basic_string<i8>, offset = <basic_string<i8>>::construct());
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field_string(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::offset_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                offset,
                Some(to_offset_string_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            OptionalStringBasicString::assign_v_string::<*mut basic_string<i8>>(&raw mut (*result).offset, offset);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::TIME_FIELDS).to_u8() != 0 {
        let mut second = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::second_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut second,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).time.second = optional::<f64>::from_v_ref(second);
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::TIME_ZONE).to_u8() != 0 {
        let mut time_zone = rt::room!(TimeZone);
        let mut found = false;
        if !Maybe::<bool>::move_to_ptr(
            &mut get_single_calendar_field::<TimeZone>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                &raw mut any,
                &raw mut time_zone,
                Some(to_temporal_time_zone_identifier_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            optional::<TimeZone>::assign_v_2(&raw mut (*result).time_zone, &raw mut time_zone);
        }
        if !found && matches!(required_fields, RequiredFields::TimeZone) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<24>(
                            Isolate::factory(isolate),
                            TIME_ZONE_MISSING.p(),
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
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
    }
    if bitand_4::<CalendarFieldsFlag, u8>(which_fields, calendar_fields_flag::YEAR_FIELDS).to_u8() != 0 {
        let mut year = 0.0f64;
        let mut found = false;
        if !Maybe::<bool>::to(
            &get_single_calendar_field::<f64>(
                isolate,
                fields,
                DirectHandle::<String>::from_handle_internalized_string(
                    FactoryBase::<Factory>::year_string::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>
                    ),
                ),
                &raw mut any,
                &raw mut year,
                Some(to_integer_with_truncation_plain),
            ),
            &raw mut found,
        ) {
            Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
            return;
        }
        if found {
            (*result).date.year = optional::<f64>::from_v_ref(year);
        }
    }
    // 10. If requiredFieldNames is partial and any is false, then
    if matches!(required_fields, RequiredFields::Partial) && !any {
        // a. Throw a TypeError exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<42>(
                        Isolate::factory(isolate),
                        rt::literal(b"Must specify at least one calendar field.\0"),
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
        Maybe::<CombinedRecord>::construct_from_null_maybe_type(ret, NULL_MAYBE);
        return;
    }
    just_move_2::<CombinedRecord>(ret, result);
}

// ====== System time ======

/// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn utc_time_zone_inner() -> TimeZone {
    let mut result = TimeZone::utc_with_provider(time_zone_provider());
    if ResultTimeZone::is_ok(&raw const result) {
        return *optional::<TimeZone>::value_mut_4(&mut ResultTimeZone::ok_time_zone(&raw mut result));
    }
    // TODO(Manishearth) use https://github.com/boa-dev/temporal/pull/554 instead
    // when we can
    TimeZone::zero()
}

/// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn utc_time_zone() -> TimeZone {
    if UTC_TZ_GUARD.begin() {
        *UTC_TZ.p() = utc_time_zone_inner();
        UTC_TZ_GUARD.end();
    }
    *UTC_TZ.p()
}

pub static UTC_TZ: rt::Global<TimeZone> = rt::Global::zeroed();

pub static UTC_TZ_GUARD: rt::StaticGuard = rt::StaticGuard::new();

// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier

pub unsafe fn system_time_zone_identifier() -> TimeZone {
    rt::object!(basic_string<i8>, tz_str = Intl::default_time_zone());
    let mut tz = ResultTimeZone::ok_time_zone(&mut TimeZone::try_from_identifier_str_with_provider(
        <basic_string<i8>>::to_string_view(tz_str),
        time_zone_provider(),
    ));
    if OptionalStorageBaseTimeZone::has_value_3(&raw const tz.base.base.base.base.base) {
        return *optional::<TimeZone>::value_mut_4(&raw mut tz);
    }
    utc_time_zone()
}

/// https://tc39.es/proposal-temporal/#sec-temporal-systemutcepochnanoseconds
pub unsafe fn system_utc_epoch_nanoseconds(isolate: *mut Isolate) -> I128Nanoseconds {
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
    if !is_undefined_object(Context::temporal_get_epoch_nanoseconds_callback(
        context.arrow().arrow().arrow() as *const Context
    )) {
        let callback = to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
            isolate,
            Context::temporal_get_epoch_nanoseconds_callback(context.arrow().arrow().arrow() as *const Context),
        );
        let api_context = Utils::to_local_native_context(context);
        let ns_int: isize = rt::known(callback)(rt::same_bytes(api_context));
        let mut ns = int128::from_isize(ns_int);
        return I128Nanoseconds {
            high: uint128_high64(uint128::from_int128(ns)),
            low: uint128_low64(uint128::from_int128(ns)),
        };
    }
    let object = V8::get_current_platform();
    let ms: f64 = Platform::current_clock_time_milliseconds_high_resolution(object);
    let mut int_part = 0.0f64;
    let frac_part: f64 = rt::math::modf(ms, &raw mut int_part);
    let mut ns = mul(int128::from_isize(rt::f64_to_isize(int_part)), int128::new(1_000_000));
    int128::add_assign(&raw mut ns, int128::from_isize(rt::f64_to_isize(rt::math::round(frac_part * 1e06))));
    I128Nanoseconds { high: uint128_high64(uint128::from_int128(ns)), low: uint128_low64(uint128::from_int128(ns)) }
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
pub unsafe fn generic_temporal_now_iso(
    isolate: *mut Isolate,
    temporal_time_zone_like: DirectHandle<Object>,
) -> Maybe<UniquePtrZonedDateTime> {
    let mut time_zone = rt::room!(TimeZone);
    // 1. If temporalTimeZoneLike is undefined, then
    if is_undefined_object(temporal_time_zone_like.deref_object()) {
        // a. Let timeZone be SystemTimeZoneIdentifier().
        time_zone = system_time_zone_identifier();
        // 2. Else,
    } else {
        // a. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        if !Maybe::<TimeZone>::move_to_time_zone(
            &mut to_temporal_time_zone_identifier(isolate, temporal_time_zone_like),
            &raw mut time_zone,
        ) {
            return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
        }
    }
    // 3. Let ns be SystemUTCEpochNanoseconds().
    let ns = system_utc_epoch_nanoseconds(isolate);
    // 4. Return ! CreateTemporalZonedDateTime(ns, timeZone, "iso8601").
    // TODO(manishearth) we can avoid the multiple layers of allocation here
    // once https://github.com/boa-dev/temporal/pull/359 lands.
    rt::scoped!(UniquePtrInstant, instant = UniquePtrInstant::new());
    if {
        rt::temp!(t, result<UniquePtrInstant, TemporalError>);
        rt::temp!(t_2, Maybe<UniquePtrInstant>);
        Instant::try_new(t.p(), ns);
        *t_2.p() = extract_rust_result_unique_ptr::<Instant>(isolate, t.live());
        !Maybe::<UniquePtrInstant>::move_to_unique_ptr_ptr(t_2.live(), &raw mut instant)
    } {
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(UniquePtrZonedDateTime, zdt = UniquePtrZonedDateTime::new());
    if {
        rt::temp!(t, result<UniquePtrZonedDateTime, TemporalError>);
        rt::temp!(t_2, Maybe<UniquePtrZonedDateTime>);
        Instant::to_zoned_date_time_iso_with_provider(t.p(), instant.arrow(), time_zone, time_zone_provider());
        *t_2.p() = extract_rust_result_unique_ptr::<ZonedDateTime>(isolate, t.live());
        !Maybe::<UniquePtrZonedDateTime>::move_to_unique_ptr_ptr(t_2.live(), &raw mut zdt)
    } {
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    just_move_3::<UniquePtrZonedDateTime>(&raw mut zdt)
}

// ====== Construction operations ======

/// Implementing val.toFoo() for different Temporal types Foo
/// (this is distinct from the ToTemporalFoo abstract operations below)
pub unsafe fn generic_to_temporal_method<DstType: Copy, T: Copy>(
    isolate: *mut Isolate,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<DstType>
where
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    result<unique_ptr<T, default_delete<T>>, TemporalError>: rt::Destroy,
    DstType: GetConstructorTarget + InitializeWithWrappedRustValue<T>,
    T: OperatorDelete,
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
{
    rt::temp!(t, CppGCManagedPtr<PlainDate>);
    rt::temp!(t_2, result<unique_ptr<T, default_delete<T>>, TemporalError>);
    *t.p() = JSTemporalPlainDate::wrapped_rust(val.arrow().arrow().arrow());
    let object = CppGCManagedPtr::<PlainDate>::raw(t.live());
    method.get::<unsafe fn(*mut result<unique_ptr<T, default_delete<T>>, TemporalError>, *const PlainDate), _>(object)(
        t_2.p(),
        method.adjust(object),
    );
    construct_rust_wrapping_type_result::<T, DstType>(isolate, t_2.live())
}

/// Same as above, but for infallible conversions
pub unsafe fn generic_to_temporal_method_val<SrcType: Copy, DstType: Copy, T: Copy, U: Copy>(
    isolate: *mut Isolate,
    val: DirectHandle<SrcType>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<DstType>
where
    unique_ptr<U, default_delete<U>>: rt::Destroy,
    SrcType: WrappedRust<T>,
    DstType: GetConstructorTarget + InitializeWithWrappedRustValue<U>,
    SharedPtrPointerVtable<*mut U, default_delete<U>, allocator<U>>: New_4<U>,
    CppGCManaged<U>: Create<U>,
{
    rt::temp!(t, CppGCManagedPtr<T>);
    rt::temp!(t_2, unique_ptr<U, default_delete<U>>);
    *t.p() = <SrcType as WrappedRust<T>>::wrapped_rust(val.arrow().arrow().arrow());
    let object = CppGCManagedPtr::<T>::raw(t.live());
    *t_2.p() = method.get::<unsafe fn(*const T) -> unique_ptr<U, default_delete<U>>, _>(object)(method.adjust(object));
    construct_rust_wrapping_type::<U, DstType>(isolate, t_2.live())
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
///
/// We split this out since Temporal is lazy-initialized; so we do not wish
/// to call construct_rust_wrapping_type in a context where Temporal has not yet
/// been initialized (e.g. DurationFormat)
pub unsafe fn to_temporal_duration_rust(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<UniquePtrDuration> {
    // 1. If item is an Object and item has an [[InitializedTemporalDuration]]
    // internal slot, then a. a. Return ! CreateTemporalDuration(item.[[Years]],
    // item.[[Months]], item.[[Weeks]], item.[[Days]], item.[[Hours]],
    // item.[[Minutes]], item.[[Seconds]], item.[[Milliseconds]],
    // item.[[Microseconds]], item.[[Nanoseconds]]).
    if is_js_temporal_duration(item.deref_object()) {
        let duration = cast::<DirectHandle<Object>, DirectHandle<JSTemporalDuration>, JSTemporalDuration, Object>(item);
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return just_move_3::<UniquePtrDuration>(
            &mut rt::scoped(Duration::clone(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )))
            .0,
        );
    }
    // 2. If item is not an Object, then
    if !is_js_receiver(item.deref_object()) {
        // a. If item is not a String, throw a TypeError exception.
        if !is_string(item.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<46>(
                            Isolate::factory(isolate),
                            rt::literal(b"Duration argument must be Duration or string.\0"),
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
            return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
        }
        let str_ = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item);
        // b. Let result be ? ParseTemporalDurationString(string).
        let mut rust_result = rt::room!(result<UniquePtrDuration, TemporalError>);
        {
            rt::temp!(t, function_25);
            rt::temp!(t_2, function_26);
            function_25::construct::<ToTemporalDurationRustClosure>(t.p(), ToTemporalDurationRustClosure { _empty: 0 });
            handle_string_encodings::<UniquePtrDuration>(&raw mut rust_result, isolate, str_, t.live(), {
                function_26::construct::<ToTemporalDurationRustClosure_2>(
                    t_2.p(),
                    ToTemporalDurationRustClosure_2 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        return extract_rust_result_unique_ptr::<Duration>(isolate, &raw mut rust_result);
    }
    rt::local!(partial = PartialDuration::construct());
    if !Maybe::<PartialDuration>::to_ptr_2(&to_temporal_partial_duration_record(isolate, item), partial) {
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    {
        rt::temp!(t, result<UniquePtrDuration, TemporalError>);
        Duration::from_partial_duration(t.p(), *partial);
        extract_rust_result_unique_ptr::<Duration>(isolate, t.live())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDurationRustClosure {
    pub _empty: u8,
}

impl ToTemporalDurationRustClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        Duration::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDurationRustClosure_2 {
    pub _empty: u8,
}

impl ToTemporalDurationRustClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        Duration::from_utf16(ret, view);
    }
}

impl Call<result<UniquePtrDuration, TemporalError>, basic_string_view<i8, CharTraitsI8>>
    for ToTemporalDurationRustClosure
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalDurationRustClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrDuration, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalDurationRustClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrDuration, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalDurationRustClosure_2::call(ret, this, view)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
pub unsafe fn to_temporal_duration(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration> {
    rt::scoped!(UniquePtrDuration, duration = UniquePtrDuration::new());
    if !Maybe::<UniquePtrDuration>::move_to_unique_ptr_ptr(
        &mut rt::scoped(to_temporal_duration_rust(isolate, item, method_name)).0,
        &raw mut duration,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    construct_rust_wrapping_type::<Duration, JSTemporalDuration>(isolate, &raw mut duration)
}

/// Used in DurationFormat
/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
///
/// Used by DurationFormat
pub unsafe fn to_temporal_duration_as_record(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<DurationRecord> {
    rt::scoped!(UniquePtrDuration, duration = UniquePtrDuration::new());
    if !Maybe::<UniquePtrDuration>::move_to_unique_ptr_ptr(
        &mut rt::scoped(to_temporal_duration_rust(isolate, item, method_name)).0,
        &raw mut duration,
    ) {
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    just_move_4::<DurationRecord>(&mut DurationRecord {
        years: Duration::years(duration.arrow()) as f64,
        months: Duration::months(duration.arrow()) as f64,
        weeks: Duration::weeks(duration.arrow()) as f64,
        time_duration: TimeDurationRecord {
            days: Duration::days(duration.arrow()) as f64,
            hours: Duration::hours(duration.arrow()) as f64,
            minutes: Duration::minutes(duration.arrow()) as f64,
            seconds: Duration::seconds(duration.arrow()) as f64,
            milliseconds: Duration::milliseconds(duration.arrow()) as f64,
            microseconds: Duration::microseconds(duration.arrow()),
            nanoseconds: Duration::nanoseconds(duration.arrow()),
        },
    })
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalinstant
pub unsafe fn to_temporal_instant(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalInstant> {
    // 1. If item is an Object, then
    // a. If item has an [[InitializedTemporalInstant]] or
    //    [[InitializedTemporalZonedDateTime]] internal slot, then
    if is_js_temporal_instant(item.deref_object()) {
        let instant = cast::<DirectHandle<Object>, DirectHandle<JSTemporalInstant>, JSTemporalInstant, Object>(item);
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return construct_rust_wrapping_type::<Instant, JSTemporalInstant>(
            isolate,
            &mut rt::scoped(Instant::clone(CppGCManagedPtr::<Instant>::arrow(
                &mut rt::scoped(JSTemporalInstant::wrapped_rust(instant.arrow().arrow().arrow())).0,
            )))
            .0,
        );
    } else if heap_object::is_js_temporal_zoned_date_time(item.deref_object()) {
        let zdt =
            cast::<DirectHandle<Object>, DirectHandle<JSTemporalZonedDateTime>, JSTemporalZonedDateTime, Object>(item);
        let ns = ZonedDateTime::epoch_nanoseconds(CppGCManagedPtr::<ZonedDateTime>::arrow(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(zdt.arrow().arrow().arrow())).0,
        ));
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return {
            rt::temp!(t, result<UniquePtrInstant, TemporalError>);
            Instant::try_new(t.p(), ns);
            construct_rust_wrapping_type_result::<Instant, JSTemporalInstant>(isolate, t.live())
        };
    }
    // c. Set item to ?ToPrimitive(item, STRING).
    let mut item_prim = DirectHandle::<Object>::new();
    if is_js_receiver(item.deref_object()) {
        if !JSReceiver::to_primitive_direct_handle(
            isolate,
            cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item),
            ToPrimitiveHint::String,
        )
        .to(&raw mut item_prim)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
    } else {
        item_prim = item;
    }
    if !is_string(item_prim.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<44>(
                        Isolate::factory(isolate),
                        rt::literal(b"Instant argument must be Instant or string.\0"),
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
    let item_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item_prim);
    let mut rust_result = rt::room!(result<UniquePtrInstant, TemporalError>);
    {
        rt::temp!(t, function_27);
        rt::temp!(t_2, function_28);
        function_27::construct::<ToTemporalInstantClosure>(t.p(), ToTemporalInstantClosure { _empty: 0 });
        handle_string_encodings::<UniquePtrInstant>(&raw mut rust_result, isolate, item_string, t.live(), {
            function_28::construct::<ToTemporalInstantClosure_2>(t_2.p(), ToTemporalInstantClosure_2 { _empty: 0 });
            t_2.live()
        });
    }
    let _rust_result = rt::guard(&raw mut rust_result);
    construct_rust_wrapping_type_result::<Instant, JSTemporalInstant>(isolate, &raw mut rust_result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalInstantClosure {
    pub _empty: u8,
}

impl ToTemporalInstantClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrInstant, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        Instant::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalInstantClosure_2 {
    pub _empty: u8,
}

impl ToTemporalInstantClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrInstant, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        Instant::from_utf16(ret, view);
    }
}

impl Call<result<UniquePtrInstant, TemporalError>, basic_string_view<i8, CharTraitsI8>> for ToTemporalInstantClosure {
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrInstant, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalInstantClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrInstant, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalInstantClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrInstant, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalInstantClosure_2::call(ret, this, view)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltime
pub unsafe fn to_temporal_time(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<44>(
                        Isolate::factory(isolate),
                        rt::literal(b"Time-like argument must be object or string\0"),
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
    let instance_type = Map::instance_type(
        HeapObject::map(
            casting::cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(item.deref_object()).arrow(),
        )
        .arrow(),
    );
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        let mut partial = *NULL_PARTIAL_TIME.p();
        // a. If item has an [[InitializedTemporalTime]] internal slot, then
        if is_js_temporal_plain_time(instance_type) {
            let cast =
                casting::cast::<DirectHandle<Object>, DirectHandle<JSTemporalPlainTime>, JSTemporalPlainTime, Object>(
                    item,
                );
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // iii. Return !CreateTemporalTime(item.[[Time]]).
            return construct_rust_wrapping_type::<PlainTime, JSTemporalPlainTime>(
                isolate,
                &mut rt::scoped(PlainTime::clone(CppGCManagedPtr::<PlainTime>::arrow(
                    &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            );
        } else if is_js_temporal_plain_date_time(instance_type) {
            // iii. Return ! CreateTemporalTime(item.[[ISODateTime]].[[Time]]).
            partial = get_partial_time_js_temporal_plain_date_time(casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalPlainDateTime>,
                JSTemporalPlainDateTime,
                Object,
            >(item));
            // c. If item has an [[InitializedTemporalZonedDateTime]] internal slot,
            // then
        } else if is_js_temporal_zoned_date_time(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[epoch_nanoseconds]]).
            partial = get_partial_time_js_temporal_zoned_date_time(casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalZonedDateTime>,
                JSTemporalZonedDateTime,
                Object,
            >(item));
            // iv. Return !CreateTemporalTime(isoDateTime.[[Time]]).
        } else {
            // d. Let result be ?ToTemporalTimeRecord(item).
            let item_recvr = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item);
            let mut record = TimeRecord::new();
            if !Maybe::<TimeRecord>::to_ptr_2(
                &to_temporal_time_record(isolate, item_recvr, method_name, Completeness::Complete),
                &raw mut record,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // e. Let resolvedOptions be ? GetOptionsObject(options).
            // f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            let mut overflow = ArithmeticOverflow::new();
            if !Maybe::<ArithmeticOverflow>::to(
                &to_temporal_overflow_handle_undefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // g. Set result to ? RegulateTime(result.[[Hour]], result.[[Minute]],
            // result.[[Second]], result.[[Millisecond]], result.[[Microsecond]],
            // result.[[Nanosecond]], overflow).
            if !Maybe::<PartialTime>::to_ptr_2(
                &TimeRecord::regulate(&raw mut record, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return {
                rt::temp!(t, result<UniquePtrPlainTime, TemporalError>);
                PlainTime::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_v_ref(overflow));
                construct_rust_wrapping_type_result::<PlainTime, JSTemporalPlainTime>(isolate, t.live())
            };
        }
        // (found in each branch above)
        let mut overflow = ArithmeticOverflow::new();
        // e. Let resolvedOptions be ?GetOptionsObject(options).
        // f. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        if !Maybe::<ArithmeticOverflow>::to(
            &to_temporal_overflow_handle_undefined(isolate, options_obj, method_name),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, result<UniquePtrPlainTime, TemporalError>);
            PlainTime::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_v_ref(overflow));
            construct_rust_wrapping_type_result::<PlainTime, JSTemporalPlainTime>(isolate, t.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<44>(
                            Isolate::factory(isolate),
                            rt::literal(b"Time-like argument must be object or string\0"),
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
        let str_ = casting::cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item);
        let mut rust_result = rt::room!(result<UniquePtrPlainTime, TemporalError>);
        {
            rt::temp!(t, function_35);
            rt::temp!(t_2, function_36);
            function_35::construct::<ToTemporalTimeClosure>(t.p(), ToTemporalTimeClosure { _empty: 0 });
            handle_string_encodings::<UniquePtrPlainTime>(&raw mut rust_result, isolate, str_, t.live(), {
                function_36::construct::<ToTemporalTimeClosure_2>(t_2.p(), ToTemporalTimeClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        rt::scoped!(UniquePtrPlainTime, time = UniquePtrPlainTime::new());
        if !Maybe::<UniquePtrPlainTime>::move_to_unique_ptr_ptr(
            &mut rt::scoped(extract_rust_result_unique_ptr::<PlainTime>(isolate, &raw mut rust_result)).0,
            &raw mut time,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        construct_rust_wrapping_type::<PlainTime, JSTemporalPlainTime>(isolate, &raw mut time)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalTimeClosure {
    pub _empty: u8,
}

impl ToTemporalTimeClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        PlainTime::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalTimeClosure_2 {
    pub _empty: u8,
}

impl ToTemporalTimeClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        PlainTime::from_utf16(ret, view);
    }
}

impl Call<result<UniquePtrPlainTime, TemporalError>, basic_string_view<i8, CharTraitsI8>> for ToTemporalTimeClosure {
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalTimeClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrPlainTime, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalTimeClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrPlainTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalTimeClosure_2::call(ret, this, view)
    }
}

/// Instead of returning Midnight, just returns null, since temporal_rs
/// handles the midnight-setting
///
/// https://tc39.es/proposal-temporal/#sec-temporal-totimerecordormidnight
pub unsafe fn to_time_record_or_midnight(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    output_time: *mut DirectHandle<JSTemporalPlainTime>,
    method_name: *const i8,
) -> Maybe<CppGCManagedPtr<PlainTime>> {
    // 1. If item is undefined, return MidnightTimeRecord().
    if is_undefined_object(item.deref_object()) {
        return just_move_3::<CppGCManagedPtr<PlainTime>>(&mut rt::scoped(CppGCManagedPtr::<PlainTime>::new()).0);
    }
    // 2. Let plainTime be ? ToTemporalTime(item).
    if !to_temporal_time(isolate, item, MaybeDirectHandle::<Object>::new(), method_name).to(output_time) {
        return Maybe::<CppGCManagedPtr<PlainTime>>::from_null_maybe_type(NULL_MAYBE);
    }
    // 3. Return plainTime.[[Time]].
    rt::scoped!(
        CppGCManagedPtr<PlainTime>,
        empty = JSTemporalPlainTime::wrapped_rust((*output_time).arrow().arrow().arrow())
    );
    just_move_3::<CppGCManagedPtr<PlainTime>>(&raw mut empty)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldate
pub unsafe fn to_temporal_date(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3a; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<40>(
                        Isolate::factory(isolate),
                        rt::literal(b"Date argument must be object or string.\0"),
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
    let instance_type = Map::instance_type(
        HeapObject::map(
            casting::cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(item.deref_object()).arrow(),
        )
        .arrow(),
    );
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        let mut partial = *NULL_PARTIAL_DATE.p();
        // a. If item has an [[InitializedTemporalDate]] internal slot, then
        if is_js_temporal_plain_date(instance_type) {
            let cast =
                casting::cast::<DirectHandle<Object>, DirectHandle<JSTemporalPlainDate>, JSTemporalPlainDate, Object>(
                    item,
                );
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return construct_rust_wrapping_type::<PlainDate, JSTemporalPlainDate>(
                isolate,
                &mut rt::scoped(PlainDate::clone(CppGCManagedPtr::<PlainDate>::arrow(
                    &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            );
        } else if is_js_temporal_zoned_date_time(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[epoch_nanoseconds]]).
            //
            // iv. Return !CreateTemporalDate(isoDateTime.[[ISODate]],
            // item.[[Calendar]]).
            partial = get_partial_date_js_temporal_zoned_date_time(casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalZonedDateTime>,
                JSTemporalZonedDateTime,
                Object,
            >(item));
            // c. If item has an [[InitializedTemporalDateTime]] internal slot, then
        } else if is_js_temporal_plain_date_time(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial = get_partial_date_js_temporal_plain_date_time(casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalPlainDateTime>,
                JSTemporalPlainDateTime,
                Object,
            >(item));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
            let item_recvr = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item);
            if !Maybe::<AnyCalendarKind>::to(
                &get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::temp!(t, Maybe<CombinedRecord>);
                prepare_calendar_fields(t.p(), isolate, kind, item_recvr, ALL_DATE_FLAGS, RequiredFields::None);
                !Maybe::<CombinedRecord>::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut overflow = ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            if !Maybe::<ArithmeticOverflow>::to(
                &to_temporal_overflow_handle_undefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if !Maybe::<PartialDate>::to_ptr(&CombinedRecord::regulate(fields, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return {
                rt::temp!(t, result<UniquePtrPlainDate, TemporalError>);
                PlainDate::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_v_ref(overflow));
                construct_rust_wrapping_type_result::<PlainDate, JSTemporalPlainDate>(isolate, t.live())
            };
        }
        // (from each branch above)
        // i. Let resolvedOptions be ? GetOptionsObject(options).
        // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, result<UniquePtrPlainDate, TemporalError>);
            PlainDate::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_nullopt_t(NULLOPT));
            construct_rust_wrapping_type_result::<PlainDate, JSTemporalPlainDate>(isolate, t.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<40>(
                            Isolate::factory(isolate),
                            rt::literal(b"Date argument must be object or string.\0"),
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
        let str_ = casting::cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item);
        // Rest of the steps handled in Rust.

        rt::scoped!(UniquePtrParsedDate, date = UniquePtrParsedDate::new());
        let mut rust_result = rt::room!(result<UniquePtrParsedDate, TemporalError>);
        {
            rt::temp!(t, function_29);
            rt::temp!(t_2, function_30);
            function_29::construct::<ToTemporalDateClosure>(t.p(), ToTemporalDateClosure { _empty: 0 });
            handle_string_encodings::<UniquePtrParsedDate>(&raw mut rust_result, isolate, str_, t.live(), {
                function_30::construct::<ToTemporalDateClosure_2>(t_2.p(), ToTemporalDateClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<UniquePtrParsedDate>::move_to_unique_ptr_ptr(
            &mut rt::scoped(extract_rust_result_unique_ptr::<ParsedDate>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, result<UniquePtrPlainDate, TemporalError>);
            PlainDate::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<PlainDate, JSTemporalPlainDate>(isolate, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDateClosure {
    pub _empty: u8,
}

impl ToTemporalDateClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ParsedDate::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDateClosure_2 {
    pub _empty: u8,
}

impl ToTemporalDateClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ParsedDate::from_utf16(ret, view);
    }
}

impl Call<result<UniquePtrParsedDate, TemporalError>, basic_string_view<i8, CharTraitsI8>> for ToTemporalDateClosure {
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalDateClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrParsedDate, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalDateClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalDateClosure_2::call(ret, this, view)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldatetime
pub unsafe fn to_temporal_date_time(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<44>(
                        Isolate::factory(isolate),
                        rt::literal(b"DateTime argument must be object or string.\0"),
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
    let instance_type = Map::instance_type(
        HeapObject::map(
            casting::cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(item.deref_object()).arrow(),
        )
        .arrow(),
    );
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        let mut partial = *NULL_PARTIAL_DATE_TIME.p();
        // a. If item has an [[InitializedTemporalDateTime]] internal slot, then
        if is_js_temporal_plain_date_time(instance_type) {
            let cast = casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalPlainDateTime>,
                JSTemporalPlainDateTime,
                Object,
            >(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return construct_rust_wrapping_type::<PlainDateTime, JSTemporalPlainDateTime>(
                isolate,
                &mut rt::scoped(PlainDateTime::clone(CppGCManagedPtr::<PlainDateTime>::arrow(
                    &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            );
        } else if is_js_temporal_zoned_date_time(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[epoch_nanoseconds]]).
            //
            // iv. Return !CreateTemporalDateTime(isoDateTime, item.[[Calendar]]).
            partial = get_partial_date_time_js_temporal_zoned_date_time(casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalZonedDateTime>,
                JSTemporalZonedDateTime,
                Object,
            >(item));
            // c. If item has an [[InitializedTemporalDate]] internal slot, then
        } else if is_js_temporal_plain_date(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial = get_partial_date_time(casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalPlainDate>,
                JSTemporalPlainDate,
                Object,
            >(item));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
            let item_recvr = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item);
            if !Maybe::<AnyCalendarKind>::to(
                &get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», « hour, minute, second, millisecond, microsecond,
            // nanosecond», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::temp!(t, Maybe<CombinedRecord>);
                prepare_calendar_fields(
                    t.p(),
                    isolate,
                    kind,
                    item_recvr,
                    flags::bitor::<CalendarFieldsFlag, u8>(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                    RequiredFields::None,
                );
                !Maybe::<CombinedRecord>::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut overflow = ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            if !Maybe::<ArithmeticOverflow>::to(
                &to_temporal_overflow_handle_undefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            if !Maybe::<PartialDateTime>::to_ptr(
                &CombinedRecord::regulate_partial_date_time(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return {
                rt::temp!(t, result<UniquePtrPlainDateTime, TemporalError>);
                PlainDateTime::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_v_ref(overflow));
                construct_rust_wrapping_type_result::<PlainDateTime, JSTemporalPlainDateTime>(isolate, t.live())
            };
        }
        let mut overflow = ArithmeticOverflow::new();
        // f. Let resolvedOptions be ?GetOptionsObject(options).
        // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        if !Maybe::<ArithmeticOverflow>::to(
            &to_temporal_overflow_handle_undefined(isolate, options_obj, method_name),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, result<UniquePtrPlainDateTime, TemporalError>);
            PlainDateTime::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_v_ref(overflow));
            construct_rust_wrapping_type_result::<PlainDateTime, JSTemporalPlainDateTime>(isolate, t.live())
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<44>(
                            Isolate::factory(isolate),
                            rt::literal(b"DateTime argument must be object or string.\0"),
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
        let str_ = casting::cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(UniquePtrParsedDateTime, date = UniquePtrParsedDateTime::new());
        let mut rust_result = rt::room!(result<UniquePtrParsedDateTime, TemporalError>);
        {
            rt::temp!(t, function_31);
            rt::temp!(t_2, function_32);
            function_31::construct::<ToTemporalDateTimeClosure>(t.p(), ToTemporalDateTimeClosure { _empty: 0 });
            handle_string_encodings::<UniquePtrParsedDateTime>(&raw mut rust_result, isolate, str_, t.live(), {
                function_32::construct::<ToTemporalDateTimeClosure_2>(
                    t_2.p(),
                    ToTemporalDateTimeClosure_2 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<UniquePtrParsedDateTime>::move_to_unique_ptr_ptr(
            &mut rt::scoped(extract_rust_result_unique_ptr::<ParsedDateTime>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, result<UniquePtrPlainDateTime, TemporalError>);
            PlainDateTime::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<PlainDateTime, JSTemporalPlainDateTime>(isolate, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDateTimeClosure {
    pub _empty: u8,
}

impl ToTemporalDateTimeClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ParsedDateTime::from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalDateTimeClosure_2 {
    pub _empty: u8,
}

impl ToTemporalDateTimeClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ParsedDateTime::from_utf16(ret, view);
    }
}

impl Call<result<UniquePtrParsedDateTime, TemporalError>, basic_string_view<i8, CharTraitsI8>>
    for ToTemporalDateTimeClosure
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalDateTimeClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrParsedDateTime, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalDateTimeClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalDateTimeClosure_2::call(ret, this, view)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalyearmonth
pub unsafe fn to_temporal_year_month(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<45>(
                        Isolate::factory(isolate),
                        rt::literal(b"YearMonth argument must be object or string.\0"),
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
    let instance_type = Map::instance_type(
        HeapObject::map(
            casting::cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(item.deref_object()).arrow(),
        )
        .arrow(),
    );
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If item has an [[InitializedTemporalYearMonth]] internal slot, then
        if is_js_temporal_plain_year_month(instance_type) {
            let cast = casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalPlainYearMonth>,
                JSTemporalPlainYearMonth,
                Object,
            >(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // iii. Return ! CreateTemporalYearMonth(item.[[ISODate]],
            // item.[[Calendar]]).
            construct_rust_wrapping_type::<PlainYearMonth, JSTemporalPlainYearMonth>(
                isolate,
                &mut rt::scoped(PlainYearMonth::clone(CppGCManagedPtr::<PlainYearMonth>::arrow(
                    &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item);
            let mut kind = AnyCalendarKind::new();
            if !Maybe::<AnyCalendarKind>::to(
                &get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code», «», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::temp!(t, Maybe<CombinedRecord>);
                prepare_calendar_fields(
                    t.p(),
                    isolate,
                    kind,
                    item_recvr,
                    bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
                    RequiredFields::None,
                );
                !Maybe::<CombinedRecord>::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = ArithmeticOverflow::new();
            if !Maybe::<ArithmeticOverflow>::to(
                &to_temporal_overflow_handle_undefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut partial = *NULL_PARTIAL_DATE.p();
            if !Maybe::<PartialDate>::to_ptr(&CombinedRecord::regulate(fields, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // f. Let isoDate be ? CalendarYearMonthFromFields(calendar, fields,
            // overflow).
            //
            // g. Return !CreateTemporalYearMonth(isoDate, calendar).
            {
                rt::temp!(t, result<UniquePtrPlainYearMonth, TemporalError>);
                PlainYearMonth::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_v_ref(overflow));
                construct_rust_wrapping_type_result::<PlainYearMonth, JSTemporalPlainYearMonth>(isolate, t.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<45>(
                            Isolate::factory(isolate),
                            rt::literal(b"YearMonth argument must be object or string.\0"),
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
        let str_ = casting::cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(UniquePtrParsedDate, date = UniquePtrParsedDate::new());
        let mut rust_result = rt::room!(result<UniquePtrParsedDate, TemporalError>);
        {
            rt::temp!(t, function_29);
            rt::temp!(t_2, function_30);
            function_29::construct::<ToTemporalYearMonthClosure>(t.p(), ToTemporalYearMonthClosure { _empty: 0 });
            handle_string_encodings::<UniquePtrParsedDate>(&raw mut rust_result, isolate, str_, t.live(), {
                function_30::construct::<ToTemporalYearMonthClosure_2>(
                    t_2.p(),
                    ToTemporalYearMonthClosure_2 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<UniquePtrParsedDate>::move_to_unique_ptr_ptr(
            &mut rt::scoped(extract_rust_result_unique_ptr::<ParsedDate>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, result<UniquePtrPlainYearMonth, TemporalError>);
            PlainYearMonth::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<PlainYearMonth, JSTemporalPlainYearMonth>(isolate, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalYearMonthClosure {
    pub _empty: u8,
}

impl ToTemporalYearMonthClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ParsedDate::year_month_from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalYearMonthClosure_2 {
    pub _empty: u8,
}

impl ToTemporalYearMonthClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ParsedDate::year_month_from_utf16(ret, view);
    }
}

impl Call<result<UniquePtrParsedDate, TemporalError>, basic_string_view<i8, CharTraitsI8>>
    for ToTemporalYearMonthClosure
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalYearMonthClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrParsedDate, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalYearMonthClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalYearMonthClosure_2::call(ret, this, view)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZDTOptions {
    pub disambiguation: Disambiguation,
    pub offset_option: OffsetDisambiguation,
    pub overflow: ArithmeticOverflow,
}

impl ZDTOptions {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            disambiguation: Disambiguation::new(),
            offset_option: OffsetDisambiguation::new(),
            overflow: ArithmeticOverflow::new(),
        }
    }
}

impl scope::New for ZDTOptions {
    #[inline(always)]
    unsafe fn new() -> Self { ZDTOptions::new() }
}

pub unsafe fn get_zdt_options(
    isolate: *mut Isolate,
    maybe_options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> Maybe<ZDTOptions> {
    let mut options = ZDTOptions {
        disambiguation: Disambiguation::from_disambiguation_value(Disambiguation::COMPATIBLE),
        offset_option: OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::REJECT),
        overflow: ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN),
    };
    let mut options_obj = DirectHandle::<Object>::new();
    if !maybe_options_obj.to_handle(&raw mut options_obj) {
        return just::<ZDTOptions>(options);
    }
    // (to_temporal_zoned_date_time) g. Let resolvedOptions be
    // ?get_options_object(options).
    //
    // (to_temporal_zoned_date_time) h. Let disambiguation be
    // ?GetTemporalDisambiguationOption(resolvedOptions).
    if !Maybe::<Disambiguation>::to(
        &get_temporal_disambiguation_option_handle_undefined(isolate, options_obj, method_name),
        &raw mut options.disambiguation,
    ) {
        return Maybe::<ZDTOptions>::from_null_maybe_type(NULL_MAYBE);
    }
    // (to_temporal_zoned_date_time) i. Let offsetOption be
    // ?GetTemporalOffsetOption(resolvedOptions, reject).
    if !Maybe::<OffsetDisambiguation>::to(
        &get_temporal_offset_option_handle_undefined(
            isolate,
            options_obj,
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::REJECT),
            method_name,
        ),
        &raw mut options.offset_option,
    ) {
        return Maybe::<ZDTOptions>::from_null_maybe_type(NULL_MAYBE);
    }
    // (to_temporal_zoned_date_time) ii. Perform
    // ?GetTemporalOverflowOption(resolvedOptions).
    if !Maybe::<ArithmeticOverflow>::to(
        &to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            method_name,
        ),
        &raw mut options.overflow,
    ) {
        return Maybe::<ZDTOptions>::from_null_maybe_type(NULL_MAYBE);
    }
    just::<ZDTOptions>(options)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalzoneddatetime
/// Note this skips the options-parsing steps and instead asks the caller to pass
/// it in
pub unsafe fn to_temporal_zoned_date_time(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<49>(
                        Isolate::factory(isolate),
                        rt::literal(b"ZonedDateTime argument must be object or string.\0"),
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
    let instance_type = Map::instance_type(
        HeapObject::map(
            casting::cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(item.deref_object()).arrow(),
        )
        .arrow(),
    );
    // 2. Let offsetBehaviour be option.
    // 3. Let matchBehaviour be match-exactly.
    // (handled in Rust)

    // 4. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If item has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if is_js_temporal_zoned_date_time(instance_type) {
            let cast = casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalZonedDateTime>,
                JSTemporalZonedDateTime,
                Object,
            >(item);
            // iii. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // iv. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // v. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            if !Maybe::<ZDTOptions>::to(&get_zdt_options(isolate, options_obj, method_name), &raw mut options) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // vi. Return !CreateTemporalZonedDateTime(item.[[EpochNanoseconds]],
            // item.[[TimeZone]], item.[[Calendar]]).
            construct_rust_wrapping_type::<ZonedDateTime, JSTemporalZonedDateTime>(
                isolate,
                &mut rt::scoped(ZonedDateTime::clone(CppGCManagedPtr::<ZonedDateTime>::arrow(
                    &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
            let item_recvr = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item);
            if !Maybe::<AnyCalendarKind>::to(
                &get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // c. Let fields be ? PrepareCalendarFields(calendar, item, « year,
            // month, month-code, day», « hour, minute, second, millisecond,
            // microsecond, nanosecond, offset, time-zone», « time-zone»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::temp!(t, Maybe<CombinedRecord>);
                prepare_calendar_fields(
                    t.p(),
                    isolate,
                    kind,
                    item_recvr,
                    flags::bitor::<CalendarFieldsFlag, u8>(
                        flags::bitor::<CalendarFieldsFlag, u8>(
                            flags::bitor::<CalendarFieldsFlag, u8>(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                            calendar_fields_flag::OFFSET,
                        ),
                        calendar_fields_flag::TIME_ZONE,
                    ),
                    RequiredFields::TimeZone,
                );
                !Maybe::<CombinedRecord>::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // h. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // i. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // j. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            if !Maybe::<ZDTOptions>::to(&get_zdt_options(isolate, options_obj, method_name), &raw mut options) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut partial = *NULL_PARTIAL_ZONED_DATE_TIME.p();
            if !Maybe::<PartialZonedDateTime>::to_ptr_2(
                &CombinedRecord::regulate_partial_zoned_date_time(fields, isolate, options.overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            {
                rt::temp!(t, result<UniquePtrZonedDateTime, TemporalError>);
                ZonedDateTime::from_partial_with_provider(
                    t.p(),
                    partial,
                    optional::<ArithmeticOverflow>::from_v_ref(options.overflow),
                    optional::<Disambiguation>::from_v_ref(options.disambiguation),
                    optional::<OffsetDisambiguation>::from_v_ref(options.offset_option),
                    time_zone_provider(),
                );
                construct_rust_wrapping_type_result::<ZonedDateTime, JSTemporalZonedDateTime>(isolate, t.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<49>(
                            Isolate::factory(isolate),
                            rt::literal(b"ZonedDateTime argument must be object or string.\0"),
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
        let str_ = casting::cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item);
        // b. Let result be ? ParseISODateTime(item, «
        // TemporalDateTimeString[+Zoned] »).
        //
        // Steps b-l handled in Rust
        rt::scoped!(UniquePtrParsedZonedDateTime, parsed = UniquePtrParsedZonedDateTime::new());
        let mut rust_result = rt::room!(result<UniquePtrParsedZonedDateTime, TemporalError>);
        {
            rt::temp!(t, function_33);
            rt::temp!(t_2, function_34);
            function_33::construct::<ToTemporalZonedDateTimeClosure>(
                t.p(),
                ToTemporalZonedDateTimeClosure { _empty: 0 },
            );
            handle_string_encodings::<UniquePtrParsedZonedDateTime>(&raw mut rust_result, isolate, str_, t.live(), {
                function_34::construct::<ToTemporalZonedDateTimeClosure_2>(
                    t_2.p(),
                    ToTemporalZonedDateTimeClosure_2 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<UniquePtrParsedZonedDateTime>::move_to_unique_ptr_ptr(
            &mut rt::scoped(extract_rust_result_unique_ptr::<ParsedZonedDateTime>(isolate, &raw mut rust_result)).0,
            &raw mut parsed,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // o. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
        // p. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
        // q. Perform ? GetTemporalOverflowOption(resolvedOptions).
        let mut options = ZDTOptions::new();
        if !Maybe::<ZDTOptions>::to(&get_zdt_options(isolate, options_obj, method_name), &raw mut options) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust
        {
            rt::temp!(t, result<UniquePtrZonedDateTime, TemporalError>);
            ZonedDateTime::from_parsed_with_provider(
                t.p(),
                parsed.deref(),
                options.disambiguation,
                options.offset_option,
                time_zone_provider(),
            );
            construct_rust_wrapping_type_result::<ZonedDateTime, JSTemporalZonedDateTime>(isolate, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalZonedDateTimeClosure {
    pub _empty: u8,
}

impl ToTemporalZonedDateTimeClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedZonedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ParsedZonedDateTime::from_utf8_with_provider(ret, view, time_zone_provider());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalZonedDateTimeClosure_2 {
    pub _empty: u8,
}

impl ToTemporalZonedDateTimeClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedZonedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ParsedZonedDateTime::from_utf16_with_provider(ret, view, time_zone_provider());
    }
}

impl Call<result<UniquePtrParsedZonedDateTime, TemporalError>, basic_string_view<i8, CharTraitsI8>>
    for ToTemporalZonedDateTimeClosure
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedZonedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalZonedDateTimeClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrParsedZonedDateTime, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalZonedDateTimeClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedZonedDateTime, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalZonedDateTimeClosure_2::call(ret, this, view)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalmonthday
pub unsafe fn to_temporal_month_day(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<44>(
                        Isolate::factory(isolate),
                        rt::literal(b"MonthDay argument must be object or string.\0"),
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
    let instance_type = Map::instance_type(
        HeapObject::map(
            casting::cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(item.deref_object()).arrow(),
        )
        .arrow(),
    );
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If item has an [[InitializedTemporalMonthDay]] internal slot, then
        if is_js_temporal_plain_month_day(instance_type) {
            let cast = casting::cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalPlainMonthDay>,
                JSTemporalPlainMonthDay,
                Object,
            >(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // iii. Return ! CreateTemporalMonthDay(item.[[ISODate]],
            // item.[[Calendar]]).
            construct_rust_wrapping_type::<PlainMonthDay, JSTemporalPlainMonthDay>(
                isolate,
                &mut rt::scoped(PlainMonthDay::clone(CppGCManagedPtr::<PlainMonthDay>::arrow(
                    &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = casting::cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item);
            let mut kind = AnyCalendarKind::new();
            if !Maybe::<AnyCalendarKind>::to(
                &get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr),
                &raw mut kind,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::temp!(t, Maybe<CombinedRecord>);
                prepare_calendar_fields(
                    t.p(),
                    isolate,
                    kind,
                    item_recvr,
                    flags::bitor::<CalendarFieldsFlag, u8>(
                        bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
                        calendar_fields_flag::DAY,
                    ),
                    RequiredFields::None,
                );
                !Maybe::<CombinedRecord>::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // Remaining steps handled in Rust

            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = ArithmeticOverflow::new();
            if !Maybe::<ArithmeticOverflow>::to(
                &to_temporal_overflow_handle_undefined(isolate, options_obj, method_name),
                &raw mut overflow,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // f. Let isoDate be ? CalendarMonthDayFromFields(calendar, fields,
            //    overflow).
            //
            // g. Return ! CreateTemporalMonthDay(isoDate, calendar).
            let mut partial = *NULL_PARTIAL_DATE.p();
            if !Maybe::<PartialDate>::to_ptr(&CombinedRecord::regulate(fields, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            {
                rt::temp!(t, result<UniquePtrPlainMonthDay, TemporalError>);
                PlainMonthDay::from_partial(t.p(), partial, optional::<ArithmeticOverflow>::from_v_ref(overflow));
                construct_rust_wrapping_type_result::<PlainMonthDay, JSTemporalPlainMonthDay>(isolate, t.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<44>(
                            Isolate::factory(isolate),
                            rt::literal(b"MonthDay argument must be object or string.\0"),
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
        let str_ = casting::cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(UniquePtrParsedDate, date = UniquePtrParsedDate::new());
        let mut rust_result = rt::room!(result<UniquePtrParsedDate, TemporalError>);
        {
            rt::temp!(t, function_29);
            rt::temp!(t_2, function_30);
            function_29::construct::<ToTemporalMonthDayClosure>(t.p(), ToTemporalMonthDayClosure { _empty: 0 });
            handle_string_encodings::<UniquePtrParsedDate>(&raw mut rust_result, isolate, str_, t.live(), {
                function_30::construct::<ToTemporalMonthDayClosure_2>(
                    t_2.p(),
                    ToTemporalMonthDayClosure_2 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<UniquePtrParsedDate>::move_to_unique_ptr_ptr(
            &mut rt::scoped(extract_rust_result_unique_ptr::<ParsedDate>(isolate, &raw mut rust_result)).0,
            &raw mut date,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        if to_temporal_overflow_handle_undefined(isolate, options_obj, method_name).is_empty() {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, result<UniquePtrPlainMonthDay, TemporalError>);
            PlainMonthDay::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<PlainMonthDay, JSTemporalPlainMonthDay>(isolate, t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalMonthDayClosure {
    pub _empty: u8,
}

impl ToTemporalMonthDayClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ParsedDate::month_day_from_utf8(ret, view);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToTemporalMonthDayClosure_2 {
    pub _empty: u8,
}

impl ToTemporalMonthDayClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ParsedDate::month_day_from_utf16(ret, view);
    }
}

impl Call<result<UniquePtrParsedDate, TemporalError>, basic_string_view<i8, CharTraitsI8>>
    for ToTemporalMonthDayClosure
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        ToTemporalMonthDayClosure::call(ret, this, view)
    }
}

impl Call<result<UniquePtrParsedDate, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for ToTemporalMonthDayClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<UniquePtrParsedDate, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        ToTemporalMonthDayClosure_2::call(ret, this, view)
    }
}

pub trait ToTemporalGeneric_2<JSType>: Sized {
    unsafe fn to_temporal_generic(
        isolate: *mut Isolate,
        item: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSType>;
}

pub unsafe fn to_temporal_generic(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    to_temporal_time(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

impl ToTemporalGeneric_2<JSTemporalPlainTime> for *mut Isolate {
    #[inline(always)]
    unsafe fn to_temporal_generic(
        isolate: Self,
        item: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSTemporalPlainTime> {
        to_temporal_generic(isolate, item, method_name)
    }
}

pub trait ToTemporalGeneric<JSType>: Sized {
    unsafe fn to_temporal_generic(
        isolate: *mut Isolate,
        item: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSType>;
}

pub unsafe fn to_temporal_generic_js_temporal_plain_date(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    to_temporal_date(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

impl ToTemporalGeneric<JSTemporalPlainDate> for *mut Isolate {
    #[inline(always)]
    unsafe fn to_temporal_generic(
        isolate: Self,
        item: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        to_temporal_generic_js_temporal_plain_date(isolate, item, method_name)
    }
}

pub unsafe fn to_temporal_generic_js_temporal_plain_date_time(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    to_temporal_date_time(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

impl ToTemporalGeneric<JSTemporalPlainDateTime> for *mut Isolate {
    #[inline(always)]
    unsafe fn to_temporal_generic(
        isolate: Self,
        item: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        to_temporal_generic_js_temporal_plain_date_time(isolate, item, method_name)
    }
}

pub unsafe fn to_temporal_generic_js_temporal_plain_year_month(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    to_temporal_year_month(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

impl ToTemporalGeneric<JSTemporalPlainYearMonth> for *mut Isolate {
    #[inline(always)]
    unsafe fn to_temporal_generic(
        isolate: Self,
        item: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
        to_temporal_generic_js_temporal_plain_year_month(isolate, item, method_name)
    }
}

pub unsafe fn to_temporal_generic_js_temporal_plain_month_day(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    to_temporal_month_day(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
}

/// These two have a different number of arguments
pub unsafe fn to_temporal_generic_js_temporal_instant(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalInstant> {
    to_temporal_instant(isolate, item, method_name)
}

impl ToTemporalGeneric_2<JSTemporalInstant> for *mut Isolate {
    #[inline(always)]
    unsafe fn to_temporal_generic(
        isolate: Self,
        item: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSTemporalInstant> {
        to_temporal_generic_js_temporal_instant(isolate, item, method_name)
    }
}

pub unsafe fn to_temporal_generic_js_temporal_zoned_date_time(
    isolate: *mut Isolate,
    item: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    to_temporal_zoned_date_time(isolate, item, MaybeDirectHandle::<Object>::new(), method_name)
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
    pub date: shared_ptr<PlainDate, *const PlainDate>,
    pub zoned: shared_ptr<ZonedDateTime, *const ZonedDateTime>,
}

impl RelativeTo {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            date: shared_ptr::<PlainDate, *const PlainDate>::new_move_move(&raw mut (*p1).date),
            zoned: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::new_move_move(&raw mut (*p1).zoned),
        }
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self {
        shared_ptr::<PlainDate, *const PlainDate>::assign_move(&raw mut (*this).date, &raw mut (*p1).date);
        shared_ptr::<ZonedDateTime, *const ZonedDateTime>::assign_move(&raw mut (*this).zoned, &raw mut (*p1).zoned);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        shared_ptr::<ZonedDateTime, *const ZonedDateTime>::destroy(&raw mut (*this).zoned);
        shared_ptr::<PlainDate, *const PlainDate>::destroy(&raw mut (*this).date);
    }
}

impl modules_fuzztest::New<*mut RelativeTo, false, (), (), (), false> for RelativeTo {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { RelativeTo::new_move(p1) }
}

impl AssignMove<*mut RelativeTo, (), ()> for RelativeTo {
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, p1: *mut Self) -> *mut Self { RelativeTo::assign_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for RelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { RelativeTo::destroy(this) }
}

impl RelativeTo {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            date: shared_ptr::<PlainDate, *const PlainDate>::new_2(),
            zoned: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn with_val(mut val: shared_ptr<PlainDate, *const PlainDate>) -> Self {
        let _val = rt::guard(&raw mut val);
        Self {
            date: shared_ptr::<PlainDate, *const PlainDate>::new_move_move(&raw mut val),
            zoned: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::new_2(),
        }
    }

    #[inline]
    pub unsafe fn with_val_zoned_date_time(mut val: shared_ptr<ZonedDateTime, *const ZonedDateTime>) -> Self {
        let _val = rt::guard(&raw mut val);
        Self {
            date: shared_ptr::<PlainDate, *const PlainDate>::new_2(),
            zoned: shared_ptr::<ZonedDateTime, *const ZonedDateTime>::new_move_move(&raw mut val),
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, owned: *mut OwnedRelativeTo) {
        (*this).date = shared_ptr::<PlainDate, *const PlainDate>::new_2();
        (*this).zoned = shared_ptr::<ZonedDateTime, *const ZonedDateTime>::new_2();
        shared_ptr::<PlainDate, *const PlainDate>::assign_unique_ptr::<UniquePtrPlainDate, default_delete<PlainDate>>(
            &raw mut (*this).date,
            &raw mut (*owned).date,
        );
        shared_ptr::<ZonedDateTime, *const ZonedDateTime>::assign_unique_ptr::<
            UniquePtrZonedDateTime,
            default_delete<ZonedDateTime>,
        >(&raw mut (*this).zoned, &raw mut (*owned).zoned);
    }

    #[inline]
    pub unsafe fn to_rust(this: *const Self) -> TemporalRsRelativeTo {
        TemporalRsRelativeTo { date: (*this).date.get(), zoned: (*this).zoned.get() }
    }
}

impl rt::Destroy for RelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RelativeTo) { RelativeTo::destroy(this) }
}

impl scope::New for RelativeTo {
    #[inline(always)]
    unsafe fn new() -> Self { RelativeTo::new() }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalrelativetooption
/// Also handles the undefined case from get_options_object
pub unsafe fn get_temporal_relative_to_option_handle_undefined(
    isolate: *mut Isolate,
    options: DirectHandle<Object>,
) -> Maybe<RelativeTo> {
    let _ret_ = rt::scoped(RelativeTo::new());
    // Default is empty
    if is_undefined_object(options.deref_object()) {
        return just_move_3::<RelativeTo>(&mut rt::scoped(RelativeTo::new()).0);
    }
    let relativeto_ident =
        FactoryBase::<Factory>::relative_to_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_and_args_internalized_string_string(
                    Isolate::factory(isolate),
                    MessageTemplate::TemporalWithArg,
                    Factory::new_string_from_static_chars::<23>(
                        Isolate::factory(isolate),
                        OPTION_MUST_BE_OBJECT.p(),
                        AllocationType::Young,
                    ),
                    relativeto_ident,
                )
                .deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
        return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
    }
    // 1. Let value be ?Get(options, "relativeTo").
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property(
        isolate,
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(options),
        DirectHandle::<Name>::from_handle_internalized_string(relativeto_ident),
    )
    .to_direct_handle(&raw mut value)
    {
        return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If value is undefined, return the Record { [[PlainRelativeTo]]:
    // undefined, [[ZonedRelativeTo]]: undefined }.
    if is_undefined_object(value.deref_object()) {
        return just_move_3::<RelativeTo>(&mut rt::scoped(RelativeTo::new()).0);
    }
    // 3. Let offsetBehaviour be option.
    // 4. Let matchBehaviour be match-exactly.

    // This error is eventually thrown by step 6a; we perform a check early
    // so that we can optimize with InstanceType. Step 5-6 are unobservable
    // in this case.
    if !is_heap_object(value.deref_object()) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<37>(
                        Isolate::factory(isolate),
                        rt::literal(b"relativeTo must be object or string.\0"),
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
        return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
    }
    let instance_type = Map::instance_type(
        HeapObject::map(cast::<TaggedObject, TaggedHeapObject, HeapObject, Object>(value.deref_object()).arrow())
            .arrow(),
    );
    // 5. If value is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If value has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if is_js_temporal_zoned_date_time(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: undefined,
            // [[ZonedRelativeTo]]: value }.
            return just_move_3::<RelativeTo>(
                &mut rt::scoped(RelativeTo::with_val_zoned_date_time(
                    shared_ptr::<ZonedDateTime, *const ZonedDateTime>::from_shared_ptr_move(
                        &mut rt::scoped(CppGCManagedPtr::<ZonedDateTime>::as_shared_ptr_2(
                            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                                cast::<
                                    DirectHandle<Object>,
                                    DirectHandle<JSTemporalZonedDateTime>,
                                    JSTemporalZonedDateTime,
                                    Object,
                                >(value)
                                .arrow()
                                .arrow()
                                .arrow(),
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
        if is_js_temporal_plain_date(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: value, [[ZonedRelativeTo]]:
            // undefined }.
            return just_move_3::<RelativeTo>(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::<PlainDate, *const PlainDate>::from_shared_ptr_move(
                    &mut rt::scoped(CppGCManagedPtr::<PlainDate>::as_shared_ptr_2(
                        &mut rt::scoped(
                            JSTemporalPlainDate::wrapped_rust(
                                cast::<
                                    DirectHandle<Object>,
                                    DirectHandle<JSTemporalPlainDate>,
                                    JSTemporalPlainDate,
                                    Object,
                                >(value)
                                .arrow()
                                .arrow()
                                .arrow(),
                            ),
                        )
                        .0,
                    ))
                    .0,
                )))
                .0,
            );
        }
        // c. If value has an [[InitializedTemporalDateTime]] internal slot, then
        if is_js_temporal_plain_date_time(instance_type) {
            // i. Let plainDate be
            // !CreateTemporalDate(value.[[ISODateTime]].[[ISODate]],
            // value.[[Calendar]]).
            let date_record = get_partial_date_js_temporal_plain_date_time(cast::<
                DirectHandle<Object>,
                DirectHandle<JSTemporalPlainDateTime>,
                JSTemporalPlainDateTime,
                Object,
            >(value));
            rt::scoped!(
                UniquePtrPlainDate,
                plain_date = UniquePtrPlainDate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            );
            if {
                rt::temp!(t, result<UniquePtrPlainDate, TemporalError>);
                rt::temp!(t_2, Maybe<UniquePtrPlainDate>);
                PlainDate::from_partial(t.p(), date_record, optional::<ArithmeticOverflow>::from_nullopt_t(NULLOPT));
                *t_2.p() = extract_rust_result_unique_ptr::<PlainDate>(isolate, t.live());
                !Maybe::<UniquePtrPlainDate>::move_to_unique_ptr_ptr(t_2.live(), &raw mut plain_date)
            } {
                return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
            }
            // ii. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return just_move_3::<RelativeTo>(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::<PlainDate, *const PlainDate>::from_unique_ptr_2(
                    &raw mut plain_date,
                )))
                .0,
            );
        }
        // d. Let calendar be ? GetTemporalCalendarIdentifierWithISODefault(value).
        let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        let value_recvr = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(value);
        if !Maybe::<AnyCalendarKind>::to(
            &get_temporal_calendar_identifier_with_iso_default(isolate, value_recvr),
            &raw mut kind,
        ) {
            return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
        }
        // e. Let fields be ? PrepareCalendarFields(calendar, value, « year, month,
        // month-code, day », « hour, minute, second, millisecond, microsecond,
        // nanosecond, offset, time-zone », «»).
        rt::object!(fields = CombinedRecord::construct());
        if {
            rt::temp!(t, Maybe<CombinedRecord>);
            prepare_calendar_fields(
                t.p(),
                isolate,
                kind,
                value_recvr,
                flags::bitor::<CalendarFieldsFlag, u8>(
                    flags::bitor::<CalendarFieldsFlag, u8>(
                        flags::bitor::<CalendarFieldsFlag, u8>(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                        calendar_fields_flag::OFFSET,
                    ),
                    calendar_fields_flag::TIME_ZONE,
                ),
                RequiredFields::None,
            );
            !Maybe::<CombinedRecord>::move_to(t.live(), fields)
        } {
            return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
        }
        let mut partial = *NULL_PARTIAL_ZONED_DATE_TIME.p();
        // f. Let result be ? InterpretTemporalDateTimeFields(calendar, fields,
        // constrain).
        // g. Let timeZone be fields.[[TimeZone]].
        // h. Let offsetString be fields.[[OffsetString]].
        // j. Let isoDate be result.[[ISODate]].
        // k. Let time be result.[[Time]].
        let overflow = ArithmeticOverflow::CONSTRAIN;
        if !Maybe::<PartialZonedDateTime>::to_ptr_2(
            &CombinedRecord::regulate_partial_zoned_date_time(
                fields,
                isolate,
                ArithmeticOverflow::from_arithmetic_overflow_value(overflow),
            ),
            &raw mut partial,
        ) {
            return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
        }
        // We use different construction methods for ZonedDateTime in these two
        // branches, so we've pulled steps 7-12 into this branch

        // 7. If timeZone is unset, then
        if !optional::<TimeZone>::to_bool_2(&raw const partial.timezone) {
            // a. Let plainDate be ? CreateTemporalDate(isoDate, calendar).
            rt::scoped!(UniquePtrPlainDate, plain_relative_to = UniquePtrPlainDate::new());
            if {
                rt::temp!(t, result<UniquePtrPlainDate, TemporalError>);
                rt::temp!(t_2, Maybe<UniquePtrPlainDate>);
                PlainDate::from_partial(t.p(), partial.date, optional::<ArithmeticOverflow>::from_v_4(overflow));
                *t_2.p() = extract_rust_result_unique_ptr::<PlainDate>(isolate, t.live());
                !Maybe::<UniquePtrPlainDate>::move_to_unique_ptr_ptr(t_2.live(), &raw mut plain_relative_to)
            } {
                return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
            }
            // b. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return just_move_3::<RelativeTo>(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::<PlainDate, *const PlainDate>::from_unique_ptr_2(
                    &raw mut plain_relative_to,
                )))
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

        rt::scoped!(UniquePtrZonedDateTime, zoned_relative_to = UniquePtrZonedDateTime::new());
        if {
            rt::temp!(t, result<UniquePtrZonedDateTime, TemporalError>);
            rt::temp!(t_2, Maybe<UniquePtrZonedDateTime>);
            ZonedDateTime::from_partial_with_provider(
                t.p(),
                partial,
                optional::<ArithmeticOverflow>::from_v_4(overflow),
                optional::<Disambiguation>::from_v_4(Disambiguation::COMPATIBLE),
                optional::<OffsetDisambiguation>::from_v_4(OffsetDisambiguation::REJECT),
                time_zone_provider(),
            );
            *t_2.p() = extract_rust_result_unique_ptr::<ZonedDateTime>(isolate, t.live());
            !Maybe::<UniquePtrZonedDateTime>::move_to_unique_ptr_ptr(t_2.live(), &raw mut zoned_relative_to)
        } {
            return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        just_move_3::<RelativeTo>(
            &mut rt::scoped(RelativeTo::with_val_zoned_date_time(
                shared_ptr::<ZonedDateTime, *const ZonedDateTime>::from_unique_ptr_2(&raw mut zoned_relative_to),
            ))
            .0,
        )
    } else {
        // a. If value is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<37>(
                            Isolate::factory(isolate),
                            rt::literal(b"relativeTo must be object or string.\0"),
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
            return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
        }
        let str_ = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(value);
        // b. Let result be ? ParseISODateTime(value, «
        // TemporalDateTimeString[+Zoned], TemporalDateTimeString[~Zoned] »). Rest
        // of the steps handled in Rust
        rt::scoped!(OwnedRelativeTo, relative_to = OwnedRelativeTo::new());
        let mut rust_result = rt::room!(result<OwnedRelativeTo, TemporalError>);
        {
            rt::temp!(t, function_37);
            rt::temp!(t_2, function_38);
            function_37::construct::<GetTemporalRelativeToOptionHandleUndefinedClosure>(
                t.p(),
                GetTemporalRelativeToOptionHandleUndefinedClosure { _empty: 0 },
            );
            handle_string_encodings::<OwnedRelativeTo>(&raw mut rust_result, isolate, str_, t.live(), {
                function_38::construct::<GetTemporalRelativeToOptionHandleUndefinedClosure_2>(
                    t_2.p(),
                    GetTemporalRelativeToOptionHandleUndefinedClosure_2 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::<OwnedRelativeTo>::move_to(
            &mut rt::scoped(extract_rust_result_owned_relative_to(isolate, &raw mut rust_result)).0,
            &raw mut relative_to,
        ) {
            return Maybe::<RelativeTo>::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        {
            rt::temp!(t, RelativeTo);
            RelativeTo::construct(t.p(), &raw mut relative_to);
            just_move_3::<RelativeTo>(t.live())
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemporalRelativeToOptionHandleUndefinedClosure {
    pub _empty: u8,
}

impl GetTemporalRelativeToOptionHandleUndefinedClosure {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<OwnedRelativeTo, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        OwnedRelativeTo::from_utf8_with_provider(ret, view, time_zone_provider());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemporalRelativeToOptionHandleUndefinedClosure_2 {
    pub _empty: u8,
}

impl GetTemporalRelativeToOptionHandleUndefinedClosure_2 {
    #[inline]
    pub unsafe fn call(
        ret: *mut result<OwnedRelativeTo, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        OwnedRelativeTo::from_utf16_with_provider(ret, view, time_zone_provider());
    }
}

impl Call<result<OwnedRelativeTo, TemporalError>, basic_string_view<i8, CharTraitsI8>>
    for GetTemporalRelativeToOptionHandleUndefinedClosure
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<OwnedRelativeTo, TemporalError>,
        this: *const Self,
        view: basic_string_view<i8, CharTraitsI8>,
    ) {
        GetTemporalRelativeToOptionHandleUndefinedClosure::call(ret, this, view)
    }
}

impl Call<result<OwnedRelativeTo, TemporalError>, basic_string_view<u16, CharTraitsU16>>
    for GetTemporalRelativeToOptionHandleUndefinedClosure_2
{
    #[inline(always)]
    unsafe fn call(
        ret: *mut result<OwnedRelativeTo, TemporalError>,
        this: *const Self,
        view: basic_string_view<u16, CharTraitsU16>,
    ) {
        GetTemporalRelativeToOptionHandleUndefinedClosure_2::call(ret, this, view)
    }
}

/// Generic function for all DifferenceTemporalFoo operations
///
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalinstant
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindate
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindatetime
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplainyearmonth
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalzoneddatetime
pub unsafe fn generic_difference_temporal_2<JSType: Copy, T: Copy>(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSType>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalDuration>
where
    *mut Isolate: ToTemporalGeneric_2<JSType>,
    JSType: WrappedRust_2<T>,
{
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSType>::new();
    if !<*mut Isolate as ToTemporalGeneric_2<JSType>>::to_temporal_generic(isolate, other_obj, method_name)
        .to(&raw mut other)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut settings = DifferenceSettings {
        largest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
        smallest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
        rounding_mode: optional::<RoundingMode>::from_nullopt_t(NULLOPT),
        increment: optional::<u32>::from_nullopt_t_u32(NULLOPT),
    };
    rt::scoped!(
        CppGCManagedPtr<T>,
        this_rust = <JSType as WrappedRust_2<T>>::wrapped_rust(handle.arrow().arrow().arrow())
    );
    rt::scoped!(
        CppGCManagedPtr<T>,
        other_rust = <JSType as WrappedRust_2<T>>::wrapped_rust(other.arrow().arrow().arrow())
    );
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<DifferenceSettings>::to_ptr_2(
        &get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional::<Unit>::from_v_ref(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result<UniquePtrDuration, TemporalError>);
    let object = CppGCManagedPtr::<T>::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result<UniquePtrDuration, TemporalError>, *const T, *const T, DifferenceSettings), _>(
            object,
        )(&raw mut diff, operation.adjust(object), CppGCManagedPtr::<T>::deref(&raw mut other_rust), settings);
    let _diff = rt::guard(&raw mut diff);
    construct_rust_wrapping_type_result::<Duration, JSTemporalDuration>(isolate, &raw mut diff)
}

pub unsafe fn generic_difference_temporal<JSType: Copy, T: Copy>(isolate: *mut Isolate, operation: rt::MemberFn, group: UnitGroup, fallback_smallest_unit: Unit, handle: DirectHandle<JSType>, other_obj: DirectHandle<Object>, options: DirectHandle<Object>, method_name: *const i8) -> MaybeDirectHandle<JSTemporalDuration> where *mut Isolate: ToTemporalGeneric<JSType>, JSType: WrappedRust<T>, T: crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar{
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSType>::new();
    if !<*mut Isolate as ToTemporalGeneric<JSType>>::to_temporal_generic(isolate, other_obj, method_name)
        .to(&raw mut other)
    {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut settings = DifferenceSettings {
        largest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
        smallest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
        rounding_mode: optional::<RoundingMode>::from_nullopt_t(NULLOPT),
        increment: optional::<u32>::from_nullopt_t_u32(NULLOPT),
    };
    rt::scoped!(
        CppGCManagedPtr<T>,
        this_rust = <JSType as WrappedRust<T>>::wrapped_rust(handle.arrow().arrow().arrow())
    );
    rt::scoped!(
        CppGCManagedPtr<T>,
        other_rust = <JSType as WrappedRust<T>>::wrapped_rust(other.arrow().arrow().arrow())
    );
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a range_error exception.
    if Calendar::kind(<T as crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar>::calendar(CppGCManagedPtr::<T>::arrow(&raw mut this_rust))).to_any_calendar_kind_value() != Calendar::kind(<T as crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar>::calendar(CppGCManagedPtr::<T>::arrow(&raw mut other_rust))).to_any_calendar_kind_value() {
        Isolate::throw(isolate, TaggedObject::from_tagged_impl(Factory::new_range_error(Isolate::factory(isolate), MessageTemplate::MismatchedCalendars).deref().base.base), std::ptr::null_mut::<MessageLocation>(), false);
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<DifferenceSettings>::to_ptr_2(
        &get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional::<Unit>::from_v_ref(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result<UniquePtrDuration, TemporalError>);
    let object = CppGCManagedPtr::<T>::raw(&raw mut this_rust);
    operation
        .get::<unsafe fn(*mut result<UniquePtrDuration, TemporalError>, *const T, *const T, DifferenceSettings), _>(
            object,
        )(&raw mut diff, operation.adjust(object), CppGCManagedPtr::<T>::deref(&raw mut other_rust), settings);
    let _diff = rt::guard(&raw mut diff);
    construct_rust_wrapping_type_result::<Duration, JSTemporalDuration>(isolate, &raw mut diff)
}

pub unsafe fn generic_difference_temporal_js_temporal_zoned_date_time(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSTemporalZonedDateTime>,
    other_obj: DirectHandle<Object>,
    options: DirectHandle<Object>,
    method_name: *const i8,
    provider: *const Provider,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !to_temporal_generic_js_temporal_zoned_date_time(isolate, other_obj, method_name).to(&raw mut other) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut settings = DifferenceSettings {
        largest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
        smallest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
        rounding_mode: optional::<RoundingMode>::from_nullopt_t(NULLOPT),
        increment: optional::<u32>::from_nullopt_t_u32(NULLOPT),
    };
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        this_rust = JSTemporalZonedDateTime::wrapped_rust(handle.arrow().arrow().arrow())
    );
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        other_rust = JSTemporalZonedDateTime::wrapped_rust(other.arrow().arrow().arrow())
    );
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a range_error exception.
    if Calendar::kind(ZonedDateTime::calendar(CppGCManagedPtr::<ZonedDateTime>::arrow(&raw mut this_rust)))
        .to_any_calendar_kind_value()
        != Calendar::kind(ZonedDateTime::calendar(CppGCManagedPtr::<ZonedDateTime>::arrow(&raw mut other_rust)))
            .to_any_calendar_kind_value()
    {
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
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    if !Maybe::<DifferenceSettings>::to_ptr_2(
        &get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional::<Unit>::from_v_ref(fallback_smallest_unit),
            method_name,
        ),
        &raw mut settings,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(result<UniquePtrDuration, TemporalError>);
    let object = CppGCManagedPtr::<ZonedDateTime>::raw(&raw mut this_rust);
    operation.get::<unsafe fn(
        *mut result<UniquePtrDuration, TemporalError>,
        *const ZonedDateTime,
        *const ZonedDateTime,
        DifferenceSettings,
        *const Provider,
    ), _>(object)(
        &raw mut diff,
        operation.adjust(object),
        CppGCManagedPtr::<ZonedDateTime>::deref(&raw mut other_rust),
        settings,
        provider,
    );
    let _diff = rt::guard(&raw mut diff);
    construct_rust_wrapping_type_result::<Duration, JSTemporalDuration>(isolate, &raw mut diff)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodate
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodatetime
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtoyearmonth
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtozoneddatetime
pub unsafe fn add_duration_to_generic<JSType: Copy, T: Copy>(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSType>,
    temporal_duration_like: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSType>
where
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    result<unique_ptr<T, default_delete<T>>, TemporalError>: rt::Destroy,
    JSType: WrappedRust<T> + GetConstructorTarget + InitializeWithWrappedRustValue<T>,
    T: OperatorDelete,
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
{
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
    if !to_temporal_duration(isolate, temporal_duration_like, method_name).to(&raw mut other_duration) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    if !Maybe::<ArithmeticOverflow>::to(
        &to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        CppGCManagedPtr<T>,
        rust_object = <JSType as WrappedRust<T>>::wrapped_rust(temporal_js_type.arrow().arrow().arrow())
    );
    // Remaining steps handled in Rust.
    let mut added = rt::room::<result<unique_ptr<T, default_delete<T>>, TemporalError>>();
    let object = CppGCManagedPtr::<T>::raw(&raw mut rust_object);
    operation.get::<unsafe fn(*mut result<unique_ptr<T, default_delete<T>>, TemporalError>, *const T, *const Duration, usize), _>(object)(&raw mut added, operation.adjust(object), CppGCManagedPtr::<Duration>::deref(&mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.arrow().arrow().arrow())).0), rt::same_bytes(optional::<ArithmeticOverflow>::from_v_ref(overflow)));
    let _added = rt::guard(&raw mut added);
    construct_rust_wrapping_type_result::<T, JSType>(isolate, &raw mut added)
}

pub unsafe fn add_duration_to_generic_js_temporal_plain_year_month(
    isolate: *mut Isolate,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalPlainYearMonth>,
    temporal_duration_like: DirectHandle<Object>,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
    if !to_temporal_duration(isolate, temporal_duration_like, method_name).to(&raw mut other_duration) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    if !Maybe::<ArithmeticOverflow>::to(
        &to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        CppGCManagedPtr<PlainYearMonth>,
        rust_object = JSTemporalPlainYearMonth::wrapped_rust(temporal_js_type.arrow().arrow().arrow())
    );
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result<UniquePtrPlainYearMonth, TemporalError>);
    let object = CppGCManagedPtr::<PlainYearMonth>::raw(&raw mut rust_object);
    operation.get::<unsafe fn(
        *mut result<UniquePtrPlainYearMonth, TemporalError>,
        *const PlainYearMonth,
        *const Duration,
        u32,
    ), _>(object)(
        &raw mut added,
        operation.adjust(object),
        CppGCManagedPtr::<Duration>::deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
        ),
        rt::same_bytes(overflow),
    );
    let _added = rt::guard(&raw mut added);
    construct_rust_wrapping_type_result::<PlainYearMonth, JSTemporalPlainYearMonth>(isolate, &raw mut added)
}

pub unsafe fn add_duration_to_generic_js_temporal_zoned_date_time(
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
    if !to_temporal_duration(isolate, temporal_duration_like, method_name).to(&raw mut other_duration) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    if !Maybe::<ArithmeticOverflow>::to(
        &to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::scoped!(
        CppGCManagedPtr<ZonedDateTime>,
        rust_object = JSTemporalZonedDateTime::wrapped_rust(temporal_js_type.arrow().arrow().arrow())
    );
    // Remaining steps handled in Rust.
    let mut added = rt::room!(result<UniquePtrZonedDateTime, TemporalError>);
    let object = CppGCManagedPtr::<ZonedDateTime>::raw(&raw mut rust_object);
    operation.get::<unsafe fn(
        *mut result<UniquePtrZonedDateTime, TemporalError>,
        *const ZonedDateTime,
        *const Duration,
        usize,
        *const Provider,
    ), _>(object)(
        &raw mut added,
        operation.adjust(object),
        CppGCManagedPtr::<Duration>::deref(
            &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
        ),
        rt::same_bytes(optional::<ArithmeticOverflow>::from_v_ref(overflow)),
        provider,
    );
    let _added = rt::guard(&raw mut added);
    construct_rust_wrapping_type_result::<ZonedDateTime, JSTemporalZonedDateTime>(isolate, &raw mut added)
}

// ====== .with() methods ======

/// Helper for generic_with: extract relevant options from options_obj, call
/// .with() on Rust type.
///
/// Steps 8 and later from
/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
pub unsafe fn generic_with_helper<T: Copy, JSType: Copy, PartialType: Copy>(
    isolate: *mut Isolate,
    rust_object: *const CppGCManagedPtr<T>,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSType>
where
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    result<unique_ptr<T, default_delete<T>>, TemporalError>: rt::Destroy,
    PartialType: scope::New + AssignMove<*const PartialType, (), ()>,
    CombinedRecord: Regulate<PartialType>,
    T: With<PartialType> + OperatorDelete,
    JSType: GetConstructorTarget + InitializeWithWrappedRustValue<T>,
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
{
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    if !Maybe::<ArithmeticOverflow>::to(
        &to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut partial = <PartialType as scope::New>::new();
    if !Maybe::<PartialType>::to_ptr(
        &<CombinedRecord as Regulate<PartialType>>::regulate(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t, result<unique_ptr<T, default_delete<T>>, TemporalError>);
        <T as With<PartialType>>::with(
            t.p(),
            (*rust_object).arrow_const(),
            partial,
            optional::<ArithmeticOverflow>::from_v_ref(overflow),
        );
        construct_rust_wrapping_type_result::<T, JSType>(isolate, t.live())
    }
}

pub trait GenericWithHelper<T, JSType, PartialType>: Sized {
    unsafe fn generic_with_helper(
        isolate: *mut Isolate,
        rust_object: *const CppGCManagedPtr<T>,
        fields: *mut CombinedRecord,
        options_obj: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSType>;
}

impl<T: Copy, U: Copy> GenericWithHelper<T, U, PartialDate> for *mut Isolate
where
    optional_2<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    result<unique_ptr<T, default_delete<T>>, TemporalError>: rt::Destroy,
    T: With<PartialDate> + OperatorDelete,
    U: GetConstructorTarget + InitializeWithWrappedRustValue<T>,
    SharedPtrPointerVtable<*mut T, default_delete<T>, allocator<T>>: New_4<T>,
    CppGCManaged<T>: Create<T>,
{
    #[inline(always)]
    unsafe fn generic_with_helper(
        isolate: Self,
        rust_object: *const CppGCManagedPtr<T>,
        fields: *mut CombinedRecord,
        options_obj: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<U> {
        generic_with_helper::<T, U, PartialDate>(isolate, rust_object, fields, options_obj, method_name)
    }
}

impl GenericWithHelper<PlainDateTime, JSTemporalPlainDateTime, PartialDateTime> for *mut Isolate {
    #[inline(always)]
    unsafe fn generic_with_helper(
        isolate: Self,
        rust_object: *const CppGCManagedPtr<PlainDateTime>,
        fields: *mut CombinedRecord,
        options_obj: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        generic_with_helper::<PlainDateTime, JSTemporalPlainDateTime, PartialDateTime>(
            isolate,
            rust_object,
            fields,
            options_obj,
            method_name,
        )
    }
}

/// ZonedDateTime needs to extract extra options
///
/// Steps 19 and later in
/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
pub unsafe fn generic_with_helper_js_temporal_zoned_date_time(
    isolate: *mut Isolate,
    rust_object: *const CppGCManagedPtr<ZonedDateTime>,
    fields: *mut CombinedRecord,
    options_obj: DirectHandle<Object>,
    method_name: *const i8,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 19. Let resolvedOptions be ? GetOptionsObject(options).

    // (Not explicitly needed since we use HandleUndefined methods)

    let mut disambiguation = Disambiguation::new();
    let mut offset_option = OffsetDisambiguation::new();
    let mut overflow = ArithmeticOverflow::new();
    // 20. Let disambiguation be
    // ? GetTemporalDisambiguationOption(resolvedOptions).
    if !Maybe::<Disambiguation>::to(
        &get_temporal_disambiguation_option_handle_undefined(isolate, options_obj, method_name),
        &raw mut disambiguation,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 21. Let offset be ? GetTemporalOffsetOption(resolvedOptions, prefer).
    if !Maybe::<OffsetDisambiguation>::to(
        &get_temporal_offset_option_handle_undefined(
            isolate,
            options_obj,
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::PREFER),
            method_name,
        ),
        &raw mut offset_option,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 22. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    if !Maybe::<ArithmeticOverflow>::to(
        &to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            method_name,
        ),
        &raw mut overflow,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut partial = *NULL_PARTIAL_ZONED_DATE_TIME.p();
    if !Maybe::<PartialZonedDateTime>::to_ptr_2(
        &CombinedRecord::regulate_partial_zoned_date_time(fields, isolate, overflow),
        &raw mut partial,
    ) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Rest handled by Rust.
    {
        rt::temp!(t, result<UniquePtrZonedDateTime, TemporalError>);
        ZonedDateTime::with_with_provider(
            t.p(),
            (*rust_object).arrow_const(),
            partial,
            optional::<Disambiguation>::from_v_ref(disambiguation),
            optional::<OffsetDisambiguation>::from_v_ref(offset_option),
            optional::<ArithmeticOverflow>::from_v_ref(overflow),
            time_zone_provider(),
        );
        construct_rust_wrapping_type_result::<ZonedDateTime, JSTemporalZonedDateTime>(isolate, t.live())
    }
}

impl GenericWithHelper<ZonedDateTime, JSTemporalZonedDateTime, PartialZonedDateTime> for *mut Isolate {
    #[inline(always)]
    unsafe fn generic_with_helper(
        isolate: Self,
        rust_object: *const CppGCManagedPtr<ZonedDateTime>,
        fields: *mut CombinedRecord,
        options_obj: DirectHandle<Object>,
        method_name: *const i8,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        generic_with_helper_js_temporal_zoned_date_time(isolate, rust_object, fields, options_obj, method_name)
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
pub unsafe fn generic_with<JSType: Copy, T: Copy, PartialType: Copy>(isolate: *mut Isolate, this_obj: DirectHandle<JSType>, temporal_like_obj: DirectHandle<Object>, options_obj: DirectHandle<Object>, flags: FlagsBytecodeGraphBuilderFlag, method_name: *const i8) -> MaybeDirectHandle<JSType> where JSType: WrappedRust<T>, T: crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar, *mut Isolate: GenericWithHelper<T, JSType, PartialType>{
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // type_error exception.

    let mut is_partial = false;
    if !Maybe::<bool>::to(&is_partial_temporal_object(isolate, temporal_like_obj), &raw mut is_partial) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    if !is_partial {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<55>(
                        Isolate::factory(isolate),
                        WITH_NO_PARTIAL.p(),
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
    // is_partial_temporal_object only returns true for valid JSReceivers.
    let options_recvr = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(temporal_like_obj);
    rt::scoped!(
        CppGCManagedPtr<T>,
        rust_object = <JSType as WrappedRust<T>>::wrapped_rust(this_obj.arrow().arrow().arrow())
    );
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = Calendar::kind(<T as crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::Calendar>::calendar(CppGCManagedPtr::<T>::arrow(&raw mut rust_object)));
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::object!(fields = CombinedRecord::construct());
    if {
        rt::temp!(t, Maybe<CombinedRecord>);
        prepare_calendar_fields(t.p(), isolate, kind, options_recvr, flags, RequiredFields::Partial);
        !Maybe::<CombinedRecord>::move_to(t.live(), fields)
    } {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by GenericWithHelper.
    // Remaining steps handled by Rust code called by GenericWithHelper.

    <*mut Isolate as GenericWithHelper<T, JSType, PartialType>>::generic_with_helper(
        isolate,
        &raw const rust_object,
        fields,
        options_obj,
        method_name,
    )
}

// ====== Misc ======

pub unsafe fn to_rust_time_zone(isolate: *mut Isolate, tz: basic_string_view<i8, CharTraitsI8>) -> Maybe<TimeZone> {
    extract_rust_result_time_zone(isolate, &mut TimeZone::try_from_str_with_provider(tz, time_zone_provider()))
}

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration
    pub unsafe fn constructor(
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
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.Duration".as_ptr(),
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
        // 2. If years is undefined, let y be 0; else let y be
        // ? to_integer_if_integral(years).
        let mut y: isize = 0;
        if !is_undefined_object(years.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, years), &raw mut y) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 3. If months is undefined, let mo be 0; else let mo be
        // ? to_integer_if_integral(months).
        let mut mo: isize = 0;
        if !is_undefined_object(months.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, months), &raw mut mo) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 4. If weeks is undefined, let w be 0; else let w be
        // ? to_integer_if_integral(weeks).
        let mut w: isize = 0;
        if !is_undefined_object(weeks.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, weeks), &raw mut w) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 5. If days is undefined, let d be 0; else let d be
        // ? to_integer_if_integral(days).
        let mut d: isize = 0;
        if !is_undefined_object(days.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, days), &raw mut d) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 6. If hours is undefined, let h be 0; else let h be
        // ? to_integer_if_integral(hours).
        let mut h: isize = 0;
        if !is_undefined_object(hours.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, hours), &raw mut h) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 7. If minutes is undefined, let m be 0; else let m be
        // ? to_integer_if_integral(minutes).
        let mut m: isize = 0;
        if !is_undefined_object(minutes.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, minutes), &raw mut m) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 8. If seconds is undefined, let s be 0; else let s be
        // ? to_integer_if_integral(seconds).
        let mut s: isize = 0;
        if !is_undefined_object(seconds.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, seconds), &raw mut s) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 9. If milliseconds is undefined, let ms be 0; else let ms be
        // ? to_integer_if_integral(milliseconds).
        let mut ms: isize = 0;
        if !is_undefined_object(milliseconds.deref_object()) {
            if !Maybe::<isize>::to(&to_integer_type_if_integral(isolate, milliseconds), &raw mut ms) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 10. If microseconds is undefined, let mis be 0; else let mis be
        // ? to_integer_if_integral(microseconds).
        let mut mis: f64 = 0.0;
        if !is_undefined_object(microseconds.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_if_integral(isolate, microseconds), &raw mut mis) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 11. If nanoseconds is undefined, let ns be 0; else let ns be
        // ? to_integer_if_integral(nanoseconds).
        let mut ns: f64 = 0.0;
        if !is_undefined_object(nanoseconds.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_if_integral(isolate, nanoseconds), &raw mut ns) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 12. Return ?CreateTemporalDuration(y, mo, w, d, h, m, s, ms, mis, ns,
        // new_target).
        {
            rt::temp!(t, result<UniquePtrDuration, TemporalError>);
            Duration::create(t.p(), y, mo, w, d, h, m, s, ms, mis, ns);
            construct_rust_wrapping_type_js_function_result::<Duration, Self>(isolate, target, new_target, t.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
    pub unsafe fn compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !to_temporal_duration(isolate, one_obj, METHOD_NAME.p() as *const i8).to(&raw mut one) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut two = DirectHandle::<Self>::new();
        if !to_temporal_duration(isolate, two_obj, METHOD_NAME.p() as *const i8).to(&raw mut two) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::scoped!(RelativeTo, relative_to = RelativeTo::new());
        if !Maybe::<RelativeTo>::move_to(
            &mut rt::scoped(get_temporal_relative_to_option_handle_undefined(isolate, options_obj)).0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut comparison: i8 = 0;
        if !Maybe::<i8>::to(
            &extract_rust_result::<i8, UnionI8Ok>(
                isolate,
                &mut Duration::compare_with_provider(
                    CppGCManagedPtr::<Duration>::arrow(
                        &mut rt::scoped(Self::wrapped_rust(one.arrow().arrow().arrow())).0,
                    ),
                    CppGCManagedPtr::<Duration>::deref(
                        &mut rt::scoped(Self::wrapped_rust(two.arrow().arrow().arrow())).0,
                    ),
                    RelativeTo::to_rust(&raw const relative_to),
                    time_zone_provider(),
                ),
            ),
            &raw mut comparison,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(comparison as i32),
            isolate,
        ))
    }
}

pub static METHOD_NAME: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"Temporal.Duration.compare"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.from
    pub unsafe fn from(isolate: *mut Isolate, item: DirectHandle<Object>) -> MaybeDirectHandle<Self> {
        to_temporal_duration(isolate, item, FROM_METHOD_NAME.p() as *const i8)
    }
}

pub static FROM_METHOD_NAME: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"Temporal.Duration.from"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
    pub unsafe fn round(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let duration be the this value.
        // 2. Perform ? RequireInternalSlot(duration,
        // [[InitializedTemporalDuration]]).

        // (handled by type system)
        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<34>(
                            Isolate::factory(isolate),
                            ROUND_TO_MISSING.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(param_string), just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<27>(
                                Isolate::factory(isolate),
                                ROUND_TO_MUST_BE_OBJECT.p(),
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
            round_to = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(round_to_obj);
        }
        // 6. Let smallestUnitPresent be true.
        // 7. Let largestUnitPresent be true.

        // (handled by Rust)

        // 8. NOTE: (...)

        // 9. Let largestUnit be ? GetTemporalUnitValuedOption(roundTo, "largestUnit",
        // unset).
        let mut largest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                round_to,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::largest_unit_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
                DefaultValue::Unset,
                ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut largest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Let relativeToRecord be ? GetTemporalRelativeToOption(roundTo).
        // 11. Let zonedRelativeTo be relativeToRecord.[[ZonedRelativeTo]].
        // 12. Let plainRelativeTo be relativeToRecord.[[PlainRelativeTo]].

        rt::scoped!(RelativeTo, relative_to = RelativeTo::new());
        if !Maybe::<RelativeTo>::move_to(
            &mut rt::scoped(get_temporal_relative_to_option_handle_undefined(
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_receiver(round_to),
            ))
            .0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 13. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::to(&get_rounding_increment_option(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 14. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 15. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", unset).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                round_to,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Unset,
                ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 16. Perform ? ValidateTemporalUnitValue(smallestUnit, datetime).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::DateTime,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust

        let options = RoundingOptions {
            largest_unit,
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
            increment: optional::<u32>::from_v_ref(rounding_increment),
        };
        let mut rounded = rt::room!(result<UniquePtrDuration, TemporalError>);
        Duration::round_with_provider(
            &raw mut rounded,
            CppGCManagedPtr::<Duration>::arrow(&mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0),
            options,
            RelativeTo::to_rust(&raw const relative_to),
            time_zone_provider(),
        );
        let _rounded = rt::guard(&raw mut rounded);
        construct_rust_wrapping_type_result::<Duration, Self>(isolate, &raw mut rounded)
    }
}

pub static ROUND_METHOD_NAME: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Temporal.Duration.prototype.round"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    pub unsafe fn total(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        total_of_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandleNumber {
        // 1. Let duration be the this value.
        // 2. Perform ? RequireInternalSlot(duration,
        // [[InitializedTemporalDuration]]).

        // (handled by type system)

        // 3. If totalOf is undefined, throw a TypeError exception.
        if is_undefined_object(total_of_obj.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<33>(
                            Isolate::factory(isolate),
                            rt::literal(b"Must specify a totalOf parameter\0"),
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
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        let factory = Isolate::factory(isolate);
        // 4. If totalOf is a String, then
        let total_of: DirectHandle<JSReceiver>;
        if is_string(total_of_obj.deref_object()) {
            // a. Let paramString be totalOf.
            let param_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(total_of_obj);
            // b. Set totalOf to ! OrdinaryObjectCreate(null).
            total_of =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
            // c. Perform ! CreateDataPropertyOrThrow(total_of, "unit", paramString).
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, total_of, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::unit_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(param_string), just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, total_of, factory->unit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set totalOf to ? GetOptionsObject(totalOf).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(total_of_obj.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<27>(
                                Isolate::factory(isolate),
                                rt::literal(b"totalOf must be an object.\0"),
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
                return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
            }
            total_of = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(total_of_obj);
        }
        // 6. NOTE (...)

        // 7. Let relativeToRecord be ? GetTemporalRelativeToOption(totalOf).
        // 8. Let zonedRelativeTo be relativeToRecord.[[ZonedRelativeTo]].
        // 9. Let plainRelativeTo be relativeToRecord.[[PlainRelativeTo]].

        rt::scoped!(RelativeTo, relative_to = RelativeTo::new());
        if !Maybe::<RelativeTo>::move_to(
            &mut rt::scoped(get_temporal_relative_to_option_handle_undefined(
                isolate,
                DirectHandle::<Object>::from_direct_handle_js_receiver(total_of),
            ))
            .0,
            &raw mut relative_to,
        ) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Let unit be ? GetTemporalUnitValuedOption(totalOf, "unit", required).
        let mut unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                total_of,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Required,
                TOTAL_METHOD_NAME.p() as *const i8,
            ),
            &raw mut unit,
        ) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        // 11. Perform ? ValidateTemporalUnitValue(unit, datetime).
        if validate_temporal_unit_value(isolate, unit, UnitGroup::DateTime, optional::<Unit>::from_nullopt_t(NULLOPT))
            .is_empty()
        {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        // We set required to true.
        // Remaining steps handled in Rust
        let mut ret_ = 0.0f64;
        if !Maybe::<f64>::to(
            &extract_rust_result::<f64, UnionOk<Ok<f64>>>(
                isolate,
                &mut Duration::total_with_provider(
                    CppGCManagedPtr::<Duration>::arrow(
                        &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
                    ),
                    *optional::<Unit>::value_mut(&raw mut unit),
                    RelativeTo::to_rust(&raw const relative_to),
                    time_zone_provider(),
                ),
            ),
            &raw mut ret_,
        ) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandleNumber::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            factory as *mut FactoryBase<Factory>,
            ret_,
        ))
    }
}

pub static TOTAL_METHOD_NAME: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Temporal.Duration.prototype.total"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
    pub unsafe fn with(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(partial = PartialDuration::construct());
        if !Maybe::<PartialDuration>::to_ptr_2(
            &to_temporal_partial_duration_record(isolate, temporal_duration_like),
            partial,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !(*partial).years.base.base.base.base.base.has_value() {
            (*partial).years = optional::<isize>::from_v(Duration::years(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).months.base.base.base.base.base.has_value() {
            (*partial).months = optional::<isize>::from_v(Duration::months(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).months.base.base.base.base.base.has_value() {
            (*partial).months = optional::<isize>::from_v(Duration::months(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).weeks.base.base.base.base.base.has_value() {
            (*partial).weeks = optional::<isize>::from_v(Duration::weeks(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).days.base.base.base.base.base.has_value() {
            (*partial).days = optional::<isize>::from_v(Duration::days(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).hours.base.base.base.base.base.has_value() {
            (*partial).hours = optional::<isize>::from_v(Duration::hours(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).minutes.base.base.base.base.base.has_value() {
            (*partial).minutes = optional::<isize>::from_v(Duration::minutes(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).seconds.base.base.base.base.base.has_value() {
            (*partial).seconds = optional::<isize>::from_v(Duration::seconds(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )));
        }
        if !(*partial).milliseconds.base.base.base.base.base.has_value() {
            (*partial).milliseconds =
                optional::<isize>::from_v(Duration::milliseconds(CppGCManagedPtr::<Duration>::arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
                )));
        }
        if !(*partial).microseconds.base.base.base.base.base.has_value() {
            (*partial).microseconds =
                optional::<f64>::from_v(Duration::microseconds(CppGCManagedPtr::<Duration>::arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
                )));
        }
        if !(*partial).nanoseconds.base.base.base.base.base.has_value() {
            (*partial).nanoseconds =
                optional::<f64>::from_v(Duration::nanoseconds(CppGCManagedPtr::<Duration>::arrow(
                    &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
                )));
        }
        {
            rt::temp!(t, result<UniquePtrDuration, TemporalError>);
            Duration::from_partial_duration(t.p(), *partial);
            construct_rust_wrapping_type_result::<Duration, Self>(isolate, t.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
    pub unsafe fn sign(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Smi> {
        let sign = Duration::sign(CppGCManagedPtr::<Duration>::arrow(
            &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
        ));
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(sign.to_sign_value()),
            isolate,
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
    pub unsafe fn blank(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Oddball> {
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Duration::sign(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            ))
            .to_sign_value()
                == TemporalRsSign::ZERO,
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
    pub unsafe fn negated(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        construct_rust_wrapping_type::<Duration, Self>(
            isolate,
            &mut rt::scoped(Duration::negated(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
    pub unsafe fn abs(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        construct_rust_wrapping_type::<Duration, Self>(
            isolate,
            &mut rt::scoped(Duration::abs(CppGCManagedPtr::<Duration>::arrow(
                &mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0,
            )))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
    pub unsafe fn add(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<Self>::new();
        if !to_temporal_duration(isolate, other, ADD_METHOD_NAME.p() as *const i8).to(&raw mut other_duration) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut result = rt::room!(result<UniquePtrDuration, TemporalError>);
        Duration::add(
            &raw mut result,
            CppGCManagedPtr::<Duration>::arrow(&mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0),
            CppGCManagedPtr::<Duration>::deref(
                &mut rt::scoped(Self::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
            ),
        );
        let _result = rt::guard(&raw mut result);
        construct_rust_wrapping_type_result::<Duration, Self>(isolate, &raw mut result)
    }
}

pub static ADD_METHOD_NAME: rt::Const<[i8; 32]> = rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
    pub unsafe fn subtract(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<Self>::new();
        if !to_temporal_duration(isolate, other, SUBTRACT_METHOD_NAME.p() as *const i8).to(&raw mut other_duration) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut result = rt::room!(result<UniquePtrDuration, TemporalError>);
        Duration::subtract(
            &raw mut result,
            CppGCManagedPtr::<Duration>::arrow(&mut rt::scoped(Self::wrapped_rust(duration.arrow().arrow().arrow())).0),
            CppGCManagedPtr::<Duration>::deref(
                &mut rt::scoped(Self::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
            ),
        );
        let _result = rt::guard(&raw mut result);
        construct_rust_wrapping_type_result::<Duration, Self>(isolate, &raw mut result)
    }
}

pub static SUBTRACT_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.subtract"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(isolate, options_obj, TO_STRING_METHOD_NAME.p() as *const i8)
        );
        // 5. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).

        let mut digits = Precision::new();
        if !Maybe::<Precision>::to(
            &get_temporal_fractional_second_digits_option(isolate, options, TO_STRING_METHOD_NAME.p() as *const i8),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Unset,
                TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8-17 performed by Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
        };
        generic_temporal_to_string_2::<Self, Duration>(
            isolate,
            duration,
            rt::MemberFn::new(
                Duration::to_string as unsafe fn(*mut ResultString, *const Duration, ToStringRoundingOptions),
            ),
            rust_options,
        )
    }
}

pub static TO_STRING_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.toString"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, duration: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_2::<Self, Duration>(
            isolate,
            duration,
            rt::MemberFn::new(
                Duration::to_string as unsafe fn(*mut ResultString, *const Duration, ToStringRoundingOptions),
            ),
            *TO_STRING_AUTO.p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        duration: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.duration.prototype.tolocalestring
        JSDurationFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_duration(duration),
            locales,
            options,
        )
    }
}

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createtemporaldate
    pub unsafe fn constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object>,
        iso_month_obj: DirectHandle<Object>,
        iso_day_obj: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainDate".as_ptr(),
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
        // 2. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let d be ? ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<25>(
                                Isolate::factory(isolate),
                                CALENDAR_MUST_BE_STRING.p(),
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
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<AnyCalendarKind>::to(
                &canonicalize_calendar(
                    isolate,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(calendar_like),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 8. If IsValidISODate(y, m, d) is false, throw a RangeError exception.
        if !is_valid_iso_date(y, m, d) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<18>(
                            Isolate::factory(isolate),
                            INVALID_ISO_DATE.p(),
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
        // Rest of the steps handled in Rust

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result<UniquePtrPlainDate, TemporalError>);
        PlainDate::try_new(&raw mut rust_object, rt::f64_to_i32(y), rt::f64_to_u8(m), rt::f64_to_u8(d), calendar);
        let _rust_object = rt::guard(&raw mut rust_object);
        construct_rust_wrapping_type_js_function_result::<PlainDate, Self>(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
    pub unsafe fn compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !to_temporal_date(isolate, one_obj, MaybeDirectHandle::<Object>::new(), COMPARE_METHOD_NAME.p() as *const i8)
            .to(&raw mut one)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut two = DirectHandle::<Self>::new();
        if !to_temporal_date(isolate, two_obj, MaybeDirectHandle::<Object>::new(), COMPARE_METHOD_NAME.p() as *const i8)
            .to(&raw mut two)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(PlainDate::compare(
                CppGCManagedPtr::<PlainDate>::deref(&mut rt::scoped(Self::wrapped_rust(one.arrow().arrow().arrow())).0),
                CppGCManagedPtr::<PlainDate>::deref(&mut rt::scoped(Self::wrapped_rust(two.arrow().arrow().arrow())).0),
            ) as i32),
            isolate,
        ))
    }
}

pub static COMPARE_METHOD_NAME: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.compare"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
    pub unsafe fn equals(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !to_temporal_date(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            EQUALS_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let equals = PlainDate::equals(
            CppGCManagedPtr::<PlainDate>::arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_date.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<PlainDate>::deref(&mut rt::scoped(Self::wrapped_rust(other.arrow().arrow().arrow())).0),
        );
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static EQUALS_METHOD_NAME: rt::Const<[i8; 36]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.equals"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
    pub unsafe fn to_plain_year_month(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
        generic_to_temporal_method::<JSTemporalPlainYearMonth, PlainYearMonth>(
            isolate,
            temporal_date,
            rt::MemberFn::new(
                PlainDate::to_plain_year_month
                    as unsafe fn(*mut result<UniquePtrPlainYearMonth, TemporalError>, *const PlainDate),
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
    pub unsafe fn to_plain_month_day(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
        generic_to_temporal_method::<JSTemporalPlainMonthDay, PlainMonthDay>(
            isolate,
            temporal_date,
            rt::MemberFn::new(
                PlainDate::to_plain_month_day
                    as unsafe fn(*mut result<UniquePtrPlainMonthDay, TemporalError>, *const PlainDate),
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
    pub unsafe fn to_plain_date_time(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_time_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        // 3. Let time be ? ToTimeRecordOrMidnight(temporalTime).
        rt::scoped!(CppGCManagedPtr<PlainTime>, maybe_time = CppGCManagedPtr::<PlainTime>::new());
        let mut time_output = DirectHandle::<JSTemporalPlainTime>::new();
        if !Maybe::<CppGCManagedPtr<PlainTime>>::move_to(
            &mut rt::scoped(to_time_record_or_midnight(
                isolate,
                temporal_time_obj,
                &raw mut time_output,
                TO_PLAIN_DATE_TIME_METHOD_NAME.p() as *const i8,
            ))
            .0,
            &raw mut maybe_time,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust.
        {
            rt::temp!(t, CppGCManagedPtr<PlainDate>);
            rt::temp!(t_2, result<UniquePtrPlainDateTime, TemporalError>);
            PlainDate::to_plain_date_time(
                t_2.p(),
                CppGCManagedPtr::<PlainDate>::arrow({
                    *t.p() = Self::wrapped_rust(temporal_date.arrow().arrow().arrow());
                    t.live()
                }),
                CppGCManagedPtr::<PlainTime>::raw(&raw mut maybe_time),
            );
            construct_rust_wrapping_type_result::<PlainDateTime, JSTemporalPlainDateTime>(isolate, t_2.live())
        }
    }
}

pub static TO_PLAIN_DATE_TIME_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toPlainDateTime"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
    pub unsafe fn with(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_date_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        generic_with::<Self, PlainDate, PartialDate>(
            isolate,
            temporal_date,
            temporal_date_like_obj,
            options_obj,
            ALL_DATE_FLAGS,
            WITH_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static WITH_METHOD_NAME: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.with"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
    pub unsafe fn with_calendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = AnyCalendarKind::new();
        if !Maybe::<AnyCalendarKind>::to(&to_temporal_calendar_identifier(isolate, calendar_id), &raw mut calendar_kind)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust
        construct_rust_wrapping_type::<PlainDate, Self>(
            isolate,
            &mut rt::scoped(PlainDate::with_calendar(
                CppGCManagedPtr::<PlainDate>::arrow(
                    &mut rt::scoped(Self::wrapped_rust(temporal_date.arrow().arrow().arrow())).0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
    pub unsafe fn to_zoned_date_time(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        item_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 1. Let temporalDate be the this value.
        // 2. Perform ? RequireInternalSlot(temporalDate,
        // [[InitializedTemporalDate]]).

        let mut time_zone = rt::room!(TimeZone);
        let mut temporal_time_obj = DirectHandle::<Object>::new();
        // 3. If item is an Object, then
        if is_js_receiver(item_obj.deref_object()) {
            let item = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item_obj);
            // a. Let timeZoneLike be ? Get(item, "timeZone").
            let mut time_zone_like = DirectHandle::<Object>::new();
            if !JSReceiver::get_property(
                isolate,
                item,
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_string::<
                    Isolate,
                >(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                )),
            )
            .to_direct_handle(&raw mut time_zone_like)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // b. If timeZoneLike is undefined, then
            if is_undefined_object(time_zone_like.deref_object()) {
                // i. Let timeZone be ? ToTemporalTimeZoneIdentifier(item).
                move_return_on_exception!(
                    &raw mut time_zone,
                    to_temporal_time_zone_identifier(
                        isolate,
                        DirectHandle::<Object>::from_direct_handle_js_receiver(item)
                    )
                );
                // ii. Let temporalTime be undefined.

                // c. Else,
            } else {
                // i. Let timeZone be ? ToTemporalTimeZoneIdentifier(timeZoneLike).
                move_return_on_exception!(
                    &raw mut time_zone,
                    to_temporal_time_zone_identifier(isolate, time_zone_like)
                );
                // ii. Let temporalTime be ? Get(item, "plainTime").
                if !JSReceiver::get_property(
                    isolate,
                    item,
                    DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::plain_time_string::<
                        Isolate,
                    >(Isolate::factory(
                        isolate,
                    )
                        as *mut FactoryBase<Factory>)),
                )
                .to_direct_handle(&raw mut temporal_time_obj)
                {
                    return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
                }
            }
            // 4. Else,
        } else {
            // a. Let timeZone be ? ToTemporalTimeZoneIdentifier(item).
            move_return_on_exception!(&raw mut time_zone, to_temporal_time_zone_identifier(isolate, item_obj));
            // b. Let temporalTime be undefined.
        }
        let mut temporal_time = DirectHandle::<JSTemporalPlainTime>::new();
        rt::scoped!(CppGCManagedPtr<PlainTime>, temporal_time_rust = CppGCManagedPtr::<PlainTime>::new());
        // 5. If temporalTime is undefined, then
        if temporal_time_obj.is_null() || is_undefined_object(temporal_time_obj.deref_object()) {
            // a. Let epochNs be ? GetStartOfDay(timeZone, temporalDate.[[ISODate]]).
            // (handled in Rust by temporal_time_rust being a null pointer)

            // 6. Else,
        } else {
            // a. Set temporalTime to ? ToTemporalTime(temporalTime).
            if !to_temporal_time(
                isolate,
                temporal_time_obj,
                MaybeDirectHandle::<Object>::new(),
                TO_ZONED_DATE_TIME_METHOD_NAME.p() as *const i8,
            )
            .to(&raw mut temporal_time)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            CppGCManagedPtr::<PlainTime>::assign_move(
                &raw mut temporal_time_rust,
                &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(temporal_time.arrow().arrow().arrow())).0,
            );
            // (Rest of the steps handled in Rust)
        }
        {
            rt::temp!(t, CppGCManagedPtr<PlainDate>);
            rt::temp!(t_2, result<UniquePtrZonedDateTime, TemporalError>);
            PlainDate::to_zoned_date_time_with_provider(
                t_2.p(),
                CppGCManagedPtr::<PlainDate>::arrow({
                    *t.p() = Self::wrapped_rust(temporal_date.arrow().arrow().arrow());
                    t.live()
                }),
                time_zone,
                CppGCManagedPtr::<PlainTime>::raw(&raw mut temporal_time_rust),
                time_zone_provider(),
            );
            construct_rust_wrapping_type_result::<ZonedDateTime, JSTemporalZonedDateTime>(isolate, t_2.live())
        }
    }
}

pub static TO_ZONED_DATE_TIME_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toZonedDateTime"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
    pub unsafe fn add(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDate(add, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic::<Self, PlainDate>(
            isolate,
            rt::MemberFn::new(
                PlainDate::add_plain
                    as unsafe fn(
                        *mut result<UniquePtrPlainDate, TemporalError>,
                        *const PlainDate,
                        *const Duration,
                        usize,
                    ),
            ),
            temporal_date,
            temporal_duration_like,
            options_obj,
            JS_TEMPORAL_PLAIN_DATE_ADD_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_ADD_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.add"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.subtract
    pub unsafe fn subtract(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDate(subtract, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic::<Self, PlainDate>(
            isolate,
            rt::MemberFn::new(
                PlainDate::subtract_plain
                    as unsafe fn(
                        *mut result<UniquePtrPlainDate, TemporalError>,
                        *const PlainDate,
                        *const Duration,
                        usize,
                    ),
            ),
            temporal_date,
            temporal_duration_like,
            options_obj,
            JS_TEMPORAL_PLAIN_DATE_SUBTRACT_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_SUBTRACT_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.subtract"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
    pub unsafe fn until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal::<Self, PlainDate>(
            isolate,
            rt::MemberFn::new(
                PlainDate::until
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainDate,
                        *const PlainDate,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Date,
            Unit::new(Unit::DAY),
            handle,
            other,
            options,
            UNTIL_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static UNTIL_METHOD_NAME: rt::Const<[i8; 35]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.until"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
    pub unsafe fn since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal::<Self, PlainDate>(
            isolate,
            rt::MemberFn::new(
                PlainDate::since
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainDate,
                        *const PlainDate,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Date,
            Unit::new(Unit::DAY),
            handle,
            other,
            options,
            SINCE_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static SINCE_METHOD_NAME: rt::Const<[i8; 35]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.since"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
    pub unsafe fn now_iso(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(UniquePtrZonedDateTime, zdt = UniquePtrZonedDateTime::new());
        if !Maybe::<UniquePtrZonedDateTime>::move_to_unique_ptr_ptr(
            &mut rt::scoped(generic_temporal_now_iso(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        construct_rust_wrapping_type::<PlainDate, Self>(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_date(zdt.arrow())).0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
    pub unsafe fn from(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_date(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            JS_TEMPORAL_PLAIN_DATE_FROM_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_FROM_METHOD_NAME: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.from"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(isolate, options_obj, JS_TEMPORAL_PLAIN_DATE_TO_STRING_METHOD_NAME.p() as *const i8)
        );
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        if !Maybe::<DisplayCalendar>::to(
            &get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_DATE_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Return TemporalDateToString(temporalDate, showCalendar).
        generic_temporal_to_string::<Self, PlainDate>(
            isolate,
            temporal_date,
            rt::MemberFn::new(
                PlainDate::to_ixdtf_string_plain as unsafe fn(*mut basic_string<i8>, *const PlainDate, u32),
            ),
            show_calendar,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TO_STRING_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.toString"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, temporal_date: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_display_calendar_value::<Self, PlainDate>(
            isolate,
            temporal_date,
            rt::MemberFn::new(
                PlainDate::to_ixdtf_string_plain as unsafe fn(*mut basic_string<i8>, *const PlainDate, u32),
            ),
            DisplayCalendar::AUTO,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindate.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_plain_date(temporal_date),
            locales,
            options,
            RequiredOption::Date,
            DefaultsOption::Date,
            c"Temporal.PlainDate.prototype.toLocaleString".as_ptr(),
        )
    }
}

pub trait GetEpochMillisecondsForUtc: Sized {
    unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize>;
}

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    pub unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        extract_rust_result::<isize, UnionOk<Ok<isize>>>(
            isolate,
            &mut PlainDate::epoch_ms_for_utc(CppGCManagedPtr::<PlainDate>::arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl GetEpochMillisecondsForUtc for JSTemporalPlainDate {
    #[inline(always)]
    unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        JSTemporalPlainDate::get_epoch_milliseconds_for_utc(this, isolate)
    }
}

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createtemporaldatetime
    pub unsafe fn constructor(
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
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainDateTime".as_ptr(),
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
        // 2. Set isoYear to ?ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. Set isoMonth to ?ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Set isoDay to ?ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. If hour is undefined, set hour to 0; else set hour to ?
        // to_integer_with_truncation(hour).
        let mut hour: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, hour_obj), &raw mut hour) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. If minute is undefined, set minute to 0; else set minute to ?
        // to_integer_with_truncation(minute).
        let mut minute: f64 = 0.0;
        if !is_undefined_object(minute_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, minute_obj), &raw mut minute) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 7. If second is undefined, set second to 0; else set second to ?
        // to_integer_with_truncation(second).
        let mut second: f64 = 0.0;
        if !is_undefined_object(second_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, second_obj), &raw mut second) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 8. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !is_undefined_object(millisecond_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, millisecond_obj), &raw mut millisecond) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 9. If microsecond is undefined, set microsecond to 0; else set microsecond
        // to ? ToIntegerWithTruncation(microsecond).

        let mut microsecond: f64 = 0.0;
        if !is_undefined_object(microsecond_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, microsecond_obj), &raw mut microsecond) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 10. If nanosecond is undefined, set nanosecond to 0; else set nanosecond to
        // ? ToIntegerWithTruncation(nanosecond).
        let mut nanosecond: f64 = 0.0;
        if !is_undefined_object(nanosecond_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, nanosecond_obj), &raw mut nanosecond) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 11. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 12. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<25>(
                                Isolate::factory(isolate),
                                CALENDAR_MUST_BE_STRING.p(),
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
            // 13. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<AnyCalendarKind>::to(
                &canonicalize_calendar(
                    isolate,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(calendar_like),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 14. If IsValidISODate(isoYear, isoMonth, isoDay) is false, throw a
        // range_error exception.
        if !is_valid_iso_date(y, m, d) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<18>(
                            Isolate::factory(isolate),
                            INVALID_ISO_DATE.p(),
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
        // 16. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a range_error exception.
        if !is_valid_time(hour, minute, second, millisecond, microsecond, nanosecond) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<13>(
                            Isolate::factory(isolate),
                            INVALID_TIME.p(),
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
        // Rest of the steps handled in Rust.

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result<UniquePtrPlainDateTime, TemporalError>);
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
        construct_rust_wrapping_type_js_function_result::<PlainDateTime, Self>(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
    pub unsafe fn from(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_date_time(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            JS_TEMPORAL_PLAIN_DATE_TIME_FROM_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_FROM_METHOD_NAME: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.from"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
    pub unsafe fn compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !to_temporal_date_time(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_DATE_TIME_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut one)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut two = DirectHandle::<Self>::new();
        if !to_temporal_date_time(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_DATE_TIME_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut two)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(PlainDateTime::compare(
                CppGCManagedPtr::<PlainDateTime>::deref(
                    &mut rt::scoped(Self::wrapped_rust(one.arrow().arrow().arrow())).0,
                ),
                CppGCManagedPtr::<PlainDateTime>::deref(
                    &mut rt::scoped(Self::wrapped_rust(two.arrow().arrow().arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_COMPARE_METHOD_NAME: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.compare"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
    pub unsafe fn equals(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !to_temporal_date_time(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_DATE_TIME_EQUALS_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let equals = PlainDateTime::equals(
            CppGCManagedPtr::<PlainDateTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(date_time.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<PlainDateTime>::deref(
                &mut rt::scoped(Self::wrapped_rust(other.arrow().arrow().arrow())).0,
            ),
        );
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_EQUALS_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.equals"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
    pub unsafe fn with(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_date_time_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        generic_with::<Self, PlainDateTime, PartialDateTime>(
            isolate,
            date_time,
            temporal_date_time_like_obj,
            options_obj,
            flags::bitor::<CalendarFieldsFlag, u8>(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
            JS_TEMPORAL_PLAIN_DATE_TIME_WITH_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_WITH_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.with"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
    pub unsafe fn with_calendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = AnyCalendarKind::new();
        if !Maybe::<AnyCalendarKind>::to(&to_temporal_calendar_identifier(isolate, calendar_id), &raw mut calendar_kind)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust
        construct_rust_wrapping_type::<PlainDateTime, Self>(
            isolate,
            &mut rt::scoped(PlainDateTime::with_calendar(
                CppGCManagedPtr::<PlainDateTime>::arrow(
                    &mut rt::scoped(Self::wrapped_rust(temporal_date.arrow().arrow().arrow())).0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplaintime
    pub unsafe fn with_plain_time(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        plain_time_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let time be ? ToTimeRecordOrMidnight(plainTimeLike).
        rt::scoped!(CppGCManagedPtr<PlainTime>, maybe_time = CppGCManagedPtr::<PlainTime>::new());
        let mut time_output = DirectHandle::<JSTemporalPlainTime>::new();
        if !Maybe::<CppGCManagedPtr<PlainTime>>::move_to(
            &mut rt::scoped(to_time_record_or_midnight(
                isolate,
                plain_time_like,
                &raw mut time_output,
                WITH_PLAIN_TIME_METHOD_NAME.p() as *const i8,
            ))
            .0,
            &raw mut maybe_time,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust.
        {
            rt::temp!(t, CppGCManagedPtr<PlainDateTime>);
            rt::temp!(t_2, result<UniquePtrPlainDateTime, TemporalError>);
            PlainDateTime::with_time(
                t_2.p(),
                CppGCManagedPtr::<PlainDateTime>::arrow({
                    *t.p() = Self::wrapped_rust(date_time.arrow().arrow().arrow());
                    t.live()
                }),
                CppGCManagedPtr::<PlainTime>::raw(&raw mut maybe_time),
            );
            construct_rust_wrapping_type_result::<PlainDateTime, Self>(isolate, t_2.live())
        }
    }
}

pub static WITH_PLAIN_TIME_METHOD_NAME: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.withPlainTime"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tozoneddatetime
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
    pub unsafe fn to_zoned_date_time(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_time_zone_like: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(TimeZone);
        move_return_on_exception!(
            &raw mut time_zone,
            to_temporal_time_zone_identifier(isolate, temporal_time_zone_like)
        );
        // 4. Let resolvedOptions be ? GetOptionsObject(options).
        // 5. Let disambiguation be ?
        // GetTemporalDisambiguationOption(resolvedOptions).

        let mut disambiguation = Disambiguation::new();
        if !Maybe::<Disambiguation>::to(
            &get_temporal_disambiguation_option_handle_undefined(
                isolate,
                options_obj,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_ZONED_DATE_TIME_METHOD_NAME.p() as *const i8,
            ),
            &raw mut disambiguation,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust.

        {
            rt::temp!(t, CppGCManagedPtr<PlainDateTime>);
            rt::temp!(t_2, result<UniquePtrZonedDateTime, TemporalError>);
            PlainDateTime::to_zoned_date_time_with_provider(
                t_2.p(),
                CppGCManagedPtr::<PlainDateTime>::arrow({
                    *t.p() = Self::wrapped_rust(date_time.arrow().arrow().arrow());
                    t.live()
                }),
                time_zone,
                disambiguation,
                time_zone_provider(),
            );
            construct_rust_wrapping_type_result::<ZonedDateTime, JSTemporalZonedDateTime>(isolate, t_2.live())
        }
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_TO_ZONED_DATE_TIME_METHOD_NAME: rt::Const<[i8; 49]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.toZonedDateTime"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(
                isolate,
                options_obj,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8
            )
        );
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        if !Maybe::<DisplayCalendar>::to(
            &get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = Precision::new();
        if !Maybe::<Precision>::to(
            &get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 7. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).

        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Unset,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
        };
        generic_temporal_to_string_to_string_rounding_options_display_calendar(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_ixdtf_string_plain
                    as unsafe fn(*mut ResultString, *const PlainDateTime, ToStringRoundingOptions, u32),
            ),
            rust_options,
            show_calendar,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.DateTime.prototype.toString"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, date_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_to_string_rounding_options_display_calendar_value(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_ixdtf_string_plain
                    as unsafe fn(*mut ResultString, *const PlainDateTime, ToStringRoundingOptions, u32),
            ),
            *TO_STRING_AUTO.p(),
            DisplayCalendar::AUTO,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindatetime.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_plain_date_time(date_time),
            locales,
            options,
            RequiredOption::Any,
            DefaultsOption::All,
            c"Temporal.PlainDateTime.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
    pub unsafe fn now_iso(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(UniquePtrZonedDateTime, zdt = UniquePtrZonedDateTime::new());
        if !Maybe::<UniquePtrZonedDateTime>::move_to_unique_ptr_ptr(
            &mut rt::scoped(generic_temporal_now_iso(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        construct_rust_wrapping_type::<PlainDateTime, Self>(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_datetime(zdt.arrow())).0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
    pub unsafe fn round(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let dateTime be the this value.
        // 2. Perform ? RequireInternalSlot(dateTime,
        // [[InitializedTemporalDateTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<34>(
                            Isolate::factory(isolate),
                            ROUND_TO_MISSING.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
            // c. c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(param_string), just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<27>(
                                Isolate::factory(isolate),
                                ROUND_TO_MUST_BE_OBJECT.p(),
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
            round_to = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(round_to_obj);
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::to(&get_rounding_increment_option(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_PLAIN_DATE_TIME_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                round_to,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Required,
                JS_TEMPORAL_PLAIN_DATE_TIME_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time, « day »).
        if validate_temporal_unit_value(isolate, smallest_unit, UnitGroup::Time, optional::<Unit>::from_v_4(Unit::DAY))
            .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust

        let options = RoundingOptions {
            largest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
            increment: optional::<u32>::from_v_ref(rounding_increment),
        };
        let mut rounded = rt::room!(result<UniquePtrPlainDateTime, TemporalError>);
        PlainDateTime::round(
            &raw mut rounded,
            CppGCManagedPtr::<PlainDateTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(date_time.arrow().arrow().arrow())).0,
            ),
            options,
        );
        let _rounded = rt::guard(&raw mut rounded);
        construct_rust_wrapping_type_result::<PlainDateTime, Self>(isolate, &raw mut rounded)
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_ROUND_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
    pub unsafe fn add(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDateTime(add, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic::<Self, PlainDateTime>(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::add_plain
                    as unsafe fn(
                        *mut result<UniquePtrPlainDateTime, TemporalError>,
                        *const PlainDateTime,
                        *const Duration,
                        usize,
                    ),
            ),
            date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_ADD_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_ADD_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.add"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
    pub unsafe fn subtract(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDateTime(subtract, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic::<Self, PlainDateTime>(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::subtract_plain
                    as unsafe fn(
                        *mut result<UniquePtrPlainDateTime, TemporalError>,
                        *const PlainDateTime,
                        *const Duration,
                        usize,
                    ),
            ),
            date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_SUBTRACT_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_SUBTRACT_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.subtract"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
    pub unsafe fn until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal::<Self, PlainDateTime>(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::until
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainDateTime,
                        *const PlainDateTime,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::DateTime,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_UNTIL_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_UNTIL_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.until"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
    pub unsafe fn since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal::<Self, PlainDateTime>(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::since
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainDateTime,
                        *const PlainDateTime,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::DateTime,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_SINCE_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_SINCE_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.since"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        generic_to_temporal_method_val::<Self, JSTemporalPlainDate, PlainDateTime, PlainDate>(
            isolate,
            date_time,
            rt::MemberFn::new(PlainDateTime::to_plain_date as unsafe fn(*const PlainDateTime) -> UniquePtrPlainDate),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
    pub unsafe fn to_plain_time(
        isolate: *mut Isolate,
        date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainTime> {
        generic_to_temporal_method_val::<Self, JSTemporalPlainTime, PlainDateTime, PlainTime>(
            isolate,
            date_time,
            rt::MemberFn::new(PlainDateTime::to_plain_time as unsafe fn(*const PlainDateTime) -> UniquePtrPlainTime),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    pub unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        extract_rust_result::<isize, UnionOk<Ok<isize>>>(
            isolate,
            &mut PlainDateTime::epoch_ms_for_utc(CppGCManagedPtr::<PlainDateTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl GetEpochMillisecondsForUtc for JSTemporalPlainDateTime {
    #[inline(always)]
    unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        JSTemporalPlainDateTime::get_epoch_milliseconds_for_utc(this, isolate)
    }
}

impl JSTemporalPlainMonthDay {
    /// ##sec-temporal.plainmonthday
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday
    pub unsafe fn constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_month_obj: DirectHandle<Object>,
        iso_day_obj: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
        reference_iso_year_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainYearMonth".as_ptr(),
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
        // 2. If referenceISOYear is undefined, then
        // a. Set referenceISOYear to 1𝔽.
        let mut reference_iso_year: f64 = 1972.0;
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let d be ? ToIntegerWithTruncation(isoYear).
        let mut d: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_day_obj), &raw mut d) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<25>(
                                Isolate::factory(isolate),
                                CALENDAR_MUST_BE_STRING.p(),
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
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<AnyCalendarKind>::to(
                &canonicalize_calendar(
                    isolate,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(calendar_like),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        if !is_undefined_object(reference_iso_year_obj.deref_object()) {
            if !Maybe::<f64>::to(
                &to_integer_with_truncation(isolate, reference_iso_year_obj),
                &raw mut reference_iso_year,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 9. If IsValidISODate(ref, m, d) is false, throw a RangeError exception.
        if !is_valid_iso_date(reference_iso_year, m, d) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<18>(
                            Isolate::factory(isolate),
                            INVALID_ISO_DATE.p(),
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
        // Rest of the steps handled in Rust.

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result<UniquePtrPlainMonthDay, TemporalError>);
        PlainMonthDay::try_new_with_overflow(
            &raw mut rust_object,
            rt::f64_to_u8(m),
            rt::f64_to_u8(d),
            calendar,
            ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::REJECT),
            optional::<i32>::from_v(rt::f64_to_i32(reference_iso_year)),
        );
        let _rust_object = rt::guard(&raw mut rust_object);
        construct_rust_wrapping_type_js_function_result::<PlainMonthDay, Self>(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
    pub unsafe fn from(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_month_day(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            JS_TEMPORAL_PLAIN_MONTH_DAY_FROM_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_FROM_METHOD_NAME: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.from"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    pub unsafe fn equals(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !to_temporal_month_day(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_MONTH_DAY_EQUALS_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let equals = PlainMonthDay::equals(
            CppGCManagedPtr::<PlainMonthDay>::arrow(
                &mut rt::scoped(Self::wrapped_rust(month_day.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<PlainMonthDay>::deref(
                &mut rt::scoped(Self::wrapped_rust(other.arrow().arrow().arrow())).0,
            ),
        );
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_EQUALS_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.prototype.equals"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
    pub unsafe fn with(
        isolate: *mut Isolate,
        temporal_month_day: DirectHandle<Self>,
        temporal_month_day_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 6. Let partialMonthDay be ? PrepareCalendarFields(calendar,
        // temporalMonthDayLike, « year, month, month-code, day », « », partial).
        generic_with::<Self, PlainMonthDay, PartialDate>(
            isolate,
            temporal_month_day,
            temporal_month_day_like_obj,
            options_obj,
            flags::bitor::<CalendarFieldsFlag, u8>(
                bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
                calendar_fields_flag::DAY,
            ),
            JS_TEMPORAL_PLAIN_MONTH_DAY_WITH_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_WITH_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.with"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        item_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        // 1. Let monthDay be the this value.
        // 2. Perform ? RequireInternalSlot(monthDay,
        // [[InitializedTemporalMonthDay]]).

        // (handled by type system)

        // 3. If item is not an Object, then
        if !is_js_receiver(item_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<33>(
                            Isolate::factory(isolate),
                            YEAR_MUST_BE_OBJECT.p(),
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
        let item = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item_obj);
        // 4. Let calendar be monthDay.[[Calendar]].
        let calendar = Calendar::kind(PlainMonthDay::calendar(CppGCManagedPtr::<PlainMonthDay>::arrow(
            &mut rt::scoped(Self::wrapped_rust(month_day.arrow().arrow().arrow())).0,
        )));
        // 5. Let fields be ISODateToFields(calendar, monthDay.[[ISODate]],
        // month-day).

        // (handled in Rust)

        // 6. Let inputFields be ? PrepareCalendarFields(calendar, item, « year », «
        // », « »).

        rt::object!(fields = CombinedRecord::construct());
        if {
            rt::temp!(t, Maybe<CombinedRecord>);
            prepare_calendar_fields(
                t.p(),
                isolate,
                calendar,
                item,
                FlagsBytecodeGraphBuilderFlag::from_flag(calendar_fields_flag::YEAR_FIELDS),
                RequiredFields::None,
            );
            !Maybe::<CombinedRecord>::move_to(t.live(), fields)
        } {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut partial_date = *NULL_PARTIAL_DATE.p();
        if !Maybe::<PartialDate>::to_ptr(
            &CombinedRecord::regulate(
                fields,
                isolate,
                ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN),
            ),
            &raw mut partial_date,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, CppGCManagedPtr<PlainMonthDay>);
            rt::temp!(t_2, result<UniquePtrPlainDate, TemporalError>);
            PlainMonthDay::to_plain_date(
                t_2.p(),
                CppGCManagedPtr::<PlainMonthDay>::arrow({
                    *t.p() = Self::wrapped_rust(month_day.arrow().arrow().arrow());
                    t.live()
                }),
                optional::<PartialDate>::from_v_5(&raw mut partial_date),
            );
            construct_rust_wrapping_type_result::<PlainDate, JSTemporalPlainDate>(isolate, t_2.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(
                isolate,
                options_obj,
                JS_TEMPORAL_PLAIN_MONTH_DAY_TO_STRING_METHOD_NAME.p() as *const i8
            )
        );
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        if !Maybe::<DisplayCalendar>::to(
            &get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_MONTH_DAY_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Return TemporalYearMonthToString(monthDay, showCalendar).
        generic_temporal_to_string::<Self, PlainMonthDay>(
            isolate,
            month_day,
            rt::MemberFn::new(
                PlainMonthDay::to_ixdtf_string_plain as unsafe fn(*mut basic_string<i8>, *const PlainMonthDay, u32),
            ),
            show_calendar,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_TO_STRING_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.prototype.toString"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, month_day: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_display_calendar_value::<Self, PlainMonthDay>(
            isolate,
            month_day,
            rt::MemberFn::new(
                PlainMonthDay::to_ixdtf_string_plain as unsafe fn(*mut basic_string<i8>, *const PlainMonthDay, u32),
            ),
            DisplayCalendar::AUTO,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        month_day: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainmonthday.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_plain_month_day(month_day),
            locales,
            options,
            RequiredOption::Date,
            DefaultsOption::Date,
            c"Temporal.PlainMonthDay.prototype.toLocaleString".as_ptr(),
        )
    }
}

pub trait GetEpochMillisecondsForUtc_2: Sized {
    unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize>;
}

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalmonthday
    pub unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        extract_rust_result::<isize, UnionOk<Ok<isize>>>(
            isolate,
            &mut PlainMonthDay::epoch_ms_for_utc(CppGCManagedPtr::<PlainMonthDay>::arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl GetEpochMillisecondsForUtc_2 for JSTemporalPlainMonthDay {
    #[inline(always)]
    unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        JSTemporalPlainMonthDay::get_epoch_milliseconds_for_utc(this, isolate)
    }
}

impl JSTemporalPlainYearMonth {
    /// ##sec-temporal.plainyearmonth
    pub unsafe fn constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object>,
        iso_month_obj: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
        reference_iso_day_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainYearMonth".as_ptr(),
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
        // 2. If referenceISODay is undefined, then
        // a. Set referenceISODay to 1𝔽.
        let mut reference_iso_day: f64 = 1.0;
        // 3. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_year_obj), &raw mut y) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        if !Maybe::<f64>::to(&to_integer_with_truncation(isolate, iso_month_obj), &raw mut m) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<25>(
                                Isolate::factory(isolate),
                                CALENDAR_MUST_BE_STRING.p(),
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
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            if !Maybe::<AnyCalendarKind>::to(
                &canonicalize_calendar(
                    isolate,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(calendar_like),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        if !is_undefined_object(reference_iso_day_obj.deref_object()) {
            if !Maybe::<f64>::to(
                &to_integer_with_truncation(isolate, reference_iso_day_obj),
                &raw mut reference_iso_day,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 9. If IsValidISODate(y, m, ref) is false, throw a RangeError exception.
        if !is_valid_iso_date(y, m, reference_iso_day) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<18>(
                            Isolate::factory(isolate),
                            INVALID_ISO_DATE.p(),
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
        // Rest of the steps handled in Rust.

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        let mut rust_object = rt::room!(result<UniquePtrPlainYearMonth, TemporalError>);
        PlainYearMonth::try_new_with_overflow(
            &raw mut rust_object,
            rt::f64_to_i32(y),
            rt::f64_to_u8(m),
            optional::<u8>::from_v(rt::f64_to_u8(reference_iso_day)),
            calendar,
            ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::REJECT),
        );
        let _rust_object = rt::guard(&raw mut rust_object);
        construct_rust_wrapping_type_js_function_result::<PlainYearMonth, Self>(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
    pub unsafe fn from(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_year_month(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_FROM_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_FROM_METHOD_NAME: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.from"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
    pub unsafe fn compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !to_temporal_year_month(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut one)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut two = DirectHandle::<Self>::new();
        if !to_temporal_year_month(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut two)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(PlainYearMonth::compare(
                CppGCManagedPtr::<PlainYearMonth>::deref(
                    &mut rt::scoped(Self::wrapped_rust(one.arrow().arrow().arrow())).0,
                ),
                CppGCManagedPtr::<PlainYearMonth>::deref(
                    &mut rt::scoped(Self::wrapped_rust(two.arrow().arrow().arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_COMPARE_METHOD_NAME: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.compare"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    pub unsafe fn equals(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !to_temporal_year_month(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_EQUALS_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let equals = PlainYearMonth::equals(
            CppGCManagedPtr::<PlainYearMonth>::arrow(
                &mut rt::scoped(Self::wrapped_rust(year_month.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<PlainYearMonth>::deref(
                &mut rt::scoped(Self::wrapped_rust(other.arrow().arrow().arrow())).0,
            ),
        );
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_EQUALS_METHOD_NAME: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.equals"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
    pub unsafe fn add(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToYearMonth(add, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic_js_temporal_plain_year_month(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::add_plain
                    as unsafe fn(
                        *mut result<UniquePtrPlainYearMonth, TemporalError>,
                        *const PlainYearMonth,
                        *const Duration,
                        u32,
                    ),
            ),
            year_month,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_ADD_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_ADD_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.add"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
    pub unsafe fn subtract(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToYearMonth(subtract, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic_js_temporal_plain_year_month(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::subtract_plain
                    as unsafe fn(
                        *mut result<UniquePtrPlainYearMonth, TemporalError>,
                        *const PlainYearMonth,
                        *const Duration,
                        u32,
                    ),
            ),
            year_month,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_SUBTRACT_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_SUBTRACT_METHOD_NAME: rt::Const<[i8; 43]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.subtract"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
    pub unsafe fn until(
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
        generic_difference_temporal::<Self, PlainYearMonth>(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::until
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainYearMonth,
                        *const PlainYearMonth,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Date,
            Unit::new(Unit::MONTH),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_UNTIL_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_UNTIL_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.until"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindyearmonth.prototype.since
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
    pub unsafe fn since(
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
        generic_difference_temporal::<Self, PlainYearMonth>(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::since
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainYearMonth,
                        *const PlainYearMonth,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Date,
            Unit::new(Unit::MONTH),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_SINCE_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_SINCE_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.since"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
    pub unsafe fn with(
        isolate: *mut Isolate,
        temporal_year_month: DirectHandle<Self>,
        temporal_year_month_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        generic_with::<Self, PlainYearMonth, PartialDate>(
            isolate,
            temporal_year_month,
            temporal_year_month_like_obj,
            options_obj,
            bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_WITH_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_WITH_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.with"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        item_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        // 1. Let yearMonth be the this value.
        // 2. Perform ? RequireInternalSlot(yearMonth,
        // [[InitializedTemporalYearMonth]]).

        // (handled by type system)

        // 3. If item is not an Object, then
        if !is_js_receiver(item_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<33>(
                            Isolate::factory(isolate),
                            YEAR_MUST_BE_OBJECT.p(),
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
        let item = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(item_obj);
        // 4. Let calendar be yearMonth.[[Calendar]].
        let calendar = Calendar::kind(PlainYearMonth::calendar(CppGCManagedPtr::<PlainYearMonth>::arrow(
            &mut rt::scoped(Self::wrapped_rust(year_month.arrow().arrow().arrow())).0,
        )));
        // 5. Let fields be ISODateToFields(calendar, yearMonth.[[ISODate]],
        // year-month).

        // (handled in Rust)

        // 6. Let inputFields be ? PrepareCalendarFields(calendar, item, « day », « »,
        // « »).

        rt::object!(fields = CombinedRecord::construct());
        if {
            rt::temp!(t, Maybe<CombinedRecord>);
            prepare_calendar_fields(
                t.p(),
                isolate,
                calendar,
                item,
                FlagsBytecodeGraphBuilderFlag::from_flag(calendar_fields_flag::DAY),
                RequiredFields::None,
            );
            !Maybe::<CombinedRecord>::move_to(t.live(), fields)
        } {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut partial_date = *NULL_PARTIAL_DATE.p();
        if !Maybe::<PartialDate>::to_ptr(
            &CombinedRecord::regulate(
                fields,
                isolate,
                ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN),
            ),
            &raw mut partial_date,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        {
            rt::temp!(t, CppGCManagedPtr<PlainYearMonth>);
            rt::temp!(t_2, result<UniquePtrPlainDate, TemporalError>);
            PlainYearMonth::to_plain_date(
                t_2.p(),
                CppGCManagedPtr::<PlainYearMonth>::arrow({
                    *t.p() = Self::wrapped_rust(year_month.arrow().arrow().arrow());
                    t.live()
                }),
                optional::<PartialDate>::from_v_5(&raw mut partial_date),
            );
            construct_rust_wrapping_type_result::<PlainDate, JSTemporalPlainDate>(isolate, t_2.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(
                isolate,
                options_obj,
                JS_TEMPORAL_PLAIN_YEAR_MONTH_TO_STRING_METHOD_NAME.p() as *const i8
            )
        );
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        if !Maybe::<DisplayCalendar>::to(
            &get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_YEAR_MONTH_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 5. Return TemporalYearMonthToString(yearMonth, showCalendar).
        generic_temporal_to_string::<Self, PlainYearMonth>(
            isolate,
            year_month,
            rt::MemberFn::new(
                PlainYearMonth::to_ixdtf_string_plain as unsafe fn(*mut basic_string<i8>, *const PlainYearMonth, u32),
            ),
            show_calendar,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_TO_STRING_METHOD_NAME: rt::Const<[i8; 43]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.toString"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        year_month: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainyearmonth.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_plain_year_month(year_month),
            locales,
            options,
            RequiredOption::Date,
            DefaultsOption::Date,
            c"Temporal.PlainYearMonth.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalyearmonth
    pub unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        extract_rust_result::<isize, UnionOk<Ok<isize>>>(
            isolate,
            &mut PlainYearMonth::epoch_ms_for_utc(CppGCManagedPtr::<PlainYearMonth>::arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl GetEpochMillisecondsForUtc_2 for JSTemporalPlainYearMonth {
    #[inline(always)]
    unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        JSTemporalPlainYearMonth::get_epoch_milliseconds_for_utc(this, isolate)
    }
}

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, year_month: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_display_calendar_value::<Self, PlainYearMonth>(
            isolate,
            year_month,
            rt::MemberFn::new(
                PlainYearMonth::to_ixdtf_string_plain as unsafe fn(*mut basic_string<i8>, *const PlainYearMonth, u32),
            ),
            DisplayCalendar::AUTO,
        )
    }
}

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal-plaintime-constructor
    pub unsafe fn constructor(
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
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.PlainTime".as_ptr(),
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
        // 2. If hour is undefined, set hour to 0; else set hour to ?
        // to_integer_with_truncation(hour).
        let mut hour: f64 = 0.0;
        if !is_undefined_object(hour_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, hour_obj), &raw mut hour) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 3. If minute is undefined, set minute to 0; else set minute to ?
        // to_integer_with_truncation(minute).
        let mut minute: f64 = 0.0;
        if !is_undefined_object(minute_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, minute_obj), &raw mut minute) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 4. If second is undefined, set second to 0; else set second to ?
        // to_integer_with_truncation(second).
        let mut second: f64 = 0.0;
        if !is_undefined_object(second_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, second_obj), &raw mut second) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 5. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !is_undefined_object(millisecond_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, millisecond_obj), &raw mut millisecond) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 6. If microsecond is undefined, set microsecond to 0; else set microsecond
        // to ? ToIntegerWithTruncation(microsecond).

        let mut microsecond: f64 = 0.0;
        if !is_undefined_object(microsecond_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, microsecond_obj), &raw mut microsecond) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 7. If nanosecond is undefined, set nanosecond to 0; else set nanosecond to
        // ? ToIntegerWithTruncation(nanosecond).

        let mut nanosecond: f64 = 0.0;
        if !is_undefined_object(nanosecond_obj.deref_object()) {
            if !Maybe::<f64>::to(&to_integer_with_truncation_or_zero(isolate, nanosecond_obj), &raw mut nanosecond) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 8. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a range_error exception.
        if !is_valid_time(hour, minute, second, millisecond, microsecond, nanosecond) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<13>(
                            Isolate::factory(isolate),
                            INVALID_TIME.p(),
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
        // Rest of the steps handled in Rust

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code
        let mut rust_object = rt::room!(result<UniquePtrPlainTime, TemporalError>);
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
        construct_rust_wrapping_type_js_function_result::<PlainTime, Self>(
            isolate,
            target,
            new_target,
            &raw mut rust_object,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
    pub unsafe fn compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !to_temporal_time(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_TIME_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut one)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut two = DirectHandle::<Self>::new();
        if !to_temporal_time(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_TIME_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut two)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(PlainTime::compare(
                CppGCManagedPtr::<PlainTime>::deref(&mut rt::scoped(Self::wrapped_rust(one.arrow().arrow().arrow())).0),
                CppGCManagedPtr::<PlainTime>::deref(&mut rt::scoped(Self::wrapped_rust(two.arrow().arrow().arrow())).0),
            ) as i32),
            isolate,
        ))
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_COMPARE_METHOD_NAME: rt::Const<[i8; 27]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.compare"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
    pub unsafe fn equals(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        // 3. Set other to ? ToTemporalTime(other).
        let mut other = DirectHandle::<Self>::new();
        if !to_temporal_time(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_PLAIN_TIME_EQUALS_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust
        let equals = PlainTime::equals(
            CppGCManagedPtr::<PlainTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<PlainTime>::deref(&mut rt::scoped(Self::wrapped_rust(other.arrow().arrow().arrow())).0),
        );
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_EQUALS_METHOD_NAME: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.equals"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
    pub unsafe fn round(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let temporalTime be the this value.
        // 2. Perform ? RequireInternalSlot(dateTime, [[InitializedTemporalTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<34>(
                            Isolate::factory(isolate),
                            ROUND_TO_MISSING.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(param_string), just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<27>(
                                Isolate::factory(isolate),
                                ROUND_TO_MUST_BE_OBJECT.p(),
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
            round_to = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(round_to_obj);
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::to(&get_rounding_increment_option(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_PLAIN_TIME_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                round_to,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    factory as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Required,
                JS_TEMPORAL_PLAIN_TIME_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust
        let options = RoundingOptions {
            largest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
            increment: optional::<u32>::from_v_ref(rounding_increment),
        };
        let mut rounded = rt::room!(result<UniquePtrPlainTime, TemporalError>);
        PlainTime::round(
            &raw mut rounded,
            CppGCManagedPtr::<PlainTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.arrow().arrow().arrow())).0,
            ),
            options,
        );
        let _rounded = rt::guard(&raw mut rounded);
        construct_rust_wrapping_type_result::<PlainTime, Self>(isolate, &raw mut rounded)
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_ROUND_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
    pub unsafe fn with(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        temporal_time_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. If ? IsPartialTemporalObject(temporalTimeLike) is false, throw a
        // type_error exception.
        let mut is_partial = false;
        if !Maybe::<bool>::to(&is_partial_temporal_object(isolate, temporal_time_like_obj), &raw mut is_partial) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        if !is_partial {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<55>(
                            Isolate::factory(isolate),
                            WITH_NO_PARTIAL.p(),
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
        // 4. Let partialTime be ? ToTemporalTimeRecord(temporalTimeLike, partial).
        let mut partial_time = TimeRecord::new();
        if !Maybe::<TimeRecord>::to_ptr_2(
            &to_temporal_time_record(
                isolate,
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(temporal_time_like_obj),
                JS_TEMPORAL_PLAIN_TIME_WITH_METHOD_NAME.p() as *const i8,
                Completeness::Partial,
            ),
            &raw mut partial_time,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Intervening steps handled by Rust, but are not externally observable

        // 17. Let resolvedOptions be ? GetOptionsObject(options).
        // 18. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

        let mut overflow = ArithmeticOverflow::new();
        if !Maybe::<ArithmeticOverflow>::to(
            &to_temporal_overflow_handle_undefined(
                isolate,
                MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
                JS_TEMPORAL_PLAIN_TIME_WITH_METHOD_NAME.p() as *const i8,
            ),
            &raw mut overflow,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 19. Let result be ? RegulateTime(hour, minute, second, millisecond,
        // microsecond, nanosecond, overflow).
        // *technically* this wants to use a full TimeRecord object with
        // all None fields filled from the PlainTime. However, we don't
        // actually need to do this: RegulateTime will ignore the None
        // fields and the Rust code below will handle the rest.
        let mut result = PartialTime::new();
        if !Maybe::<PartialTime>::to_ptr_2(
            &TimeRecord::regulate(&raw mut partial_time, isolate, overflow),
            &raw mut result,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 20. Return ! CreateTemporalTime(result).
        {
            rt::temp!(t, CppGCManagedPtr<PlainTime>);
            rt::temp!(t_2, result<UniquePtrPlainTime, TemporalError>);
            PlainTime::with(
                t_2.p(),
                CppGCManagedPtr::<PlainTime>::arrow({
                    *t.p() = Self::wrapped_rust(temporal_time.arrow().arrow().arrow());
                    t.live()
                }),
                result,
                optional::<ArithmeticOverflow>::from_v_ref(overflow),
            );
            construct_rust_wrapping_type_result::<PlainTime, Self>(isolate, t_2.live())
        }
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_WITH_METHOD_NAME: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.with"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
    pub unsafe fn now_iso(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(UniquePtrZonedDateTime, zdt = UniquePtrZonedDateTime::new());
        if !Maybe::<UniquePtrZonedDateTime>::move_to_unique_ptr_ptr(
            &mut rt::scoped(generic_temporal_now_iso(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        construct_rust_wrapping_type::<PlainTime, Self>(
            isolate,
            &mut rt::scoped(ZonedDateTime::to_plain_time(zdt.arrow())).0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
    pub unsafe fn from(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut item = DirectHandle::<Self>::new();
        if !to_temporal_time(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            JS_TEMPORAL_PLAIN_TIME_FROM_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut item)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(item)
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_FROM_METHOD_NAME: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.from"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
    pub unsafe fn add(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !to_temporal_duration(
            isolate,
            temporal_duration_like,
            JS_TEMPORAL_PLAIN_TIME_ADD_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other_duration)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut added = rt::room!(result<UniquePtrPlainTime, TemporalError>);
        PlainTime::add(
            &raw mut added,
            CppGCManagedPtr::<PlainTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<Duration>::deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
            ),
        );
        let _added = rt::guard(&raw mut added);
        construct_rust_wrapping_type_result::<PlainTime, Self>(isolate, &raw mut added)
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_ADD_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.add"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
    pub unsafe fn subtract(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !to_temporal_duration(
            isolate,
            temporal_duration_like,
            JS_TEMPORAL_PLAIN_TIME_SUBTRACT_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other_duration)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut subtracted = rt::room!(result<UniquePtrPlainTime, TemporalError>);
        PlainTime::subtract(
            &raw mut subtracted,
            CppGCManagedPtr::<PlainTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(temporal_time.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<Duration>::deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
            ),
        );
        let _subtracted = rt::guard(&raw mut subtracted);
        construct_rust_wrapping_type_result::<PlainTime, Self>(isolate, &raw mut subtracted)
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_SUBTRACT_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.subtract"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
    pub unsafe fn until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_2::<Self, PlainTime>(
            isolate,
            rt::MemberFn::new(
                PlainTime::until
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainTime,
                        *const PlainTime,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_TIME_UNTIL_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_UNTIL_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.until"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
    pub unsafe fn since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_2::<Self, PlainTime>(
            isolate,
            rt::MemberFn::new(
                PlainTime::since
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const PlainTime,
                        *const PlainTime,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_TIME_SINCE_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_SINCE_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.since"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(isolate, options_obj, JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p() as *const i8)
        );
        // 5. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).

        let mut digits = Precision::new();
        if !Maybe::<Precision>::to(
            &get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Unset,
                JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8-10 performed by Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
        };
        generic_temporal_to_string_2::<Self, PlainTime>(
            isolate,
            temporal_time,
            rt::MemberFn::new(
                PlainTime::to_ixdtf_string as unsafe fn(*mut ResultString, *const PlainTime, ToStringRoundingOptions),
            ),
            rust_options,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.toString"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, temporal_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_2::<Self, PlainTime>(
            isolate,
            temporal_time,
            rt::MemberFn::new(
                PlainTime::to_ixdtf_string as unsafe fn(*mut ResultString, *const PlainTime, ToStringRoundingOptions),
            ),
            *TO_STRING_AUTO.p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        temporal_time: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaintime.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_plain_time(temporal_time),
            locales,
            options,
            RequiredOption::Time,
            DefaultsOption::Time,
            c"Temporal.PlainTime.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaltime
    pub unsafe fn get_epoch_milliseconds_for_utc(this: *mut Self, isolate: *mut Isolate) -> Maybe<isize> {
        extract_rust_result::<isize, UnionOk<Ok<isize>>>(
            isolate,
            &mut PlainTime::epoch_ms_for_utc(CppGCManagedPtr::<PlainTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(this)).0,
            )),
        )
    }
}

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime
    pub unsafe fn constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        epoch_nanoseconds_obj: DirectHandle<Object>,
        time_zone_like: DirectHandle<Object>,
        calendar_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, throw a TypeError exception.
        if is_undefined(new_target.deref_heap_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.ZonedDateTime".as_ptr(),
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
        // 2. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle::<BigInt>::new();
        if !BigInt::from_object_direct_handle(isolate, epoch_nanoseconds_obj).to(&raw mut epoch_nanoseconds) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. If IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // range_error exception.
        let mut ns = rt::room!(I128Nanoseconds);
        if !Maybe::<I128Nanoseconds>::to_ptr_2(&get_i128_from_bigint(isolate, epoch_nanoseconds), &raw mut ns) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 4. If timeZone is not a String, throw a TypeError exception.
        if !is_string(time_zone_like.deref_object()) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<25>(
                            Isolate::factory(isolate),
                            rt::literal(b"Time zone must be string\0"),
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
        let tz_str = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(time_zone_like);
        rt::object!(basic_string<i8>, tz_stdstr = String::to_std_string(tz_str.arrow().arrow().arrow()));
        // 5. Let timeZoneParse be ? ParseTimeZoneIdentifier(timeZone).
        // 6. If timeZoneParse.[[OffsetMinutes]] is empty, then
        //   a. Let identifierRecord be
        //   GetAvailableNamedTimeZoneIdentifier(timeZoneParse.[[Name]]). b. If
        //   identifierRecord is empty, throw a range_error exception. c. Set timeZone
        //   to identifierRecord.[[Identifier]].
        // 7. Else,
        //   a. Set timeZone to
        //   FormatOffsetTimeZoneIdentifier(timeZoneParse.[[OffsetMinutes]]).
        let mut time_zone = rt::room!(TimeZone);
        move_return_on_exception!(
            &raw mut time_zone,
            extract_rust_result_time_zone(
                isolate,
                &mut TimeZone::try_from_identifier_str_with_provider(
                    <basic_string<i8>>::to_string_view(tz_stdstr),
                    time_zone_provider()
                )
            )
        );
        // 8. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        // We pre-parsed "iso8601" so we can do steps 9 and 10 in a branch
        if !is_undefined_object(calendar_like.deref_object()) {
            // 9. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<25>(
                                Isolate::factory(isolate),
                                CALENDAR_MUST_BE_STRING.p(),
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
            // 10. Set calendar to ? CanonicalizeCalendar(calendar).
            if !Maybe::<AnyCalendarKind>::to(
                &canonicalize_calendar(
                    isolate,
                    cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(calendar_like),
                ),
                &raw mut calendar,
            ) {
                return MaybeDirectHandle::<Self>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        }
        // 11. Return ? CreateTemporalZonedDateTime(epochNanoseconds, timeZone,
        // calendar, new_target).
        {
            rt::temp!(t, result<UniquePtrZonedDateTime, TemporalError>);
            ZonedDateTime::try_new_with_provider(t.p(), ns, calendar, time_zone, time_zone_provider());
            construct_rust_wrapping_type_js_function_result::<ZonedDateTime, Self>(
                isolate,
                target,
                new_target,
                t.live(),
            )
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
    pub unsafe fn hours_in_day(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandleNumber {
        let mut hours = 0.0f64;
        if !Maybe::<f64>::to(
            &extract_rust_result::<f64, UnionOk<Ok<f64>>>(
                isolate,
                &mut ZonedDateTime::hours_in_day_with_provider(
                    CppGCManagedPtr::<ZonedDateTime>::arrow(
                        &mut rt::scoped(Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow())).0,
                    ),
                    time_zone_provider(),
                ),
            ),
            &raw mut hours,
        ) {
            return MaybeDirectHandleNumber::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandleNumber::from_handle::<Union<Smi, HeapNumber>>(FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            hours,
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
    pub unsafe fn from(
        isolate: *mut Isolate,
        item_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_zoned_date_time(
            isolate,
            item_obj,
            MaybeDirectHandle::<Object>::from_direct_handle(options_obj),
            JS_TEMPORAL_ZONED_DATE_TIME_FROM_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_FROM_METHOD_NAME: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.from"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
    pub unsafe fn compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !to_temporal_zoned_date_time(
            isolate,
            one_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_ZONED_DATE_TIME_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut one)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut two = DirectHandle::<Self>::new();
        if !to_temporal_zoned_date_time(
            isolate,
            two_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_ZONED_DATE_TIME_COMPARE_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut two)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(ZonedDateTime::compare_instant(
                CppGCManagedPtr::<ZonedDateTime>::arrow(
                    &mut rt::scoped(Self::wrapped_rust(one.arrow().arrow().arrow())).0,
                ),
                CppGCManagedPtr::<ZonedDateTime>::deref(
                    &mut rt::scoped(Self::wrapped_rust(two.arrow().arrow().arrow())).0,
                ),
            ) as i32),
            isolate,
        ))
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_COMPARE_METHOD_NAME: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.compare"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
    pub unsafe fn equals(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        // 3. Set other to ? ToTemporalZonedDateTime(other).
        let mut other = DirectHandle::<Self>::new();
        if !to_temporal_zoned_date_time(
            isolate,
            other_obj,
            MaybeDirectHandle::<Object>::new(),
            JS_TEMPORAL_ZONED_DATE_TIME_EQUALS_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust.
        let mut result = ZonedDateTime::equals_with_provider(
            CppGCManagedPtr::<ZonedDateTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow())).0,
            ),
            CppGCManagedPtr::<ZonedDateTime>::deref(
                &mut rt::scoped(Self::wrapped_rust(other.arrow().arrow().arrow())).0,
            ),
            time_zone_provider(),
        );
        let mut equals = false;
        if !Maybe::<bool>::to(&extract_rust_result::<bool, UnionBool>(isolate, &raw mut result), &raw mut equals) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            equals,
        ))
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_EQUALS_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.equals"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
    pub unsafe fn with(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        temporal_zoned_date_time_like_obj: DirectHandle<Object>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        generic_with::<Self, ZonedDateTime, PartialZonedDateTime>(
            isolate,
            zoned_date_time,
            temporal_zoned_date_time_like_obj,
            options_obj,
            flags::bitor::<CalendarFieldsFlag, u8>(
                flags::bitor::<CalendarFieldsFlag, u8>(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                calendar_fields_flag::OFFSET,
            ),
            JS_TEMPORAL_ZONED_DATE_TIME_WITH_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_WITH_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.with"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
    pub unsafe fn with_calendar(
        isolate: *mut Isolate,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = AnyCalendarKind::new();
        if !Maybe::<AnyCalendarKind>::to(&to_temporal_calendar_identifier(isolate, calendar_id), &raw mut calendar_kind)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust
        construct_rust_wrapping_type::<ZonedDateTime, Self>(
            isolate,
            &mut rt::scoped(ZonedDateTime::with_calendar(
                CppGCManagedPtr::<ZonedDateTime>::arrow(
                    &mut rt::scoped(Self::wrapped_rust(temporal_date.arrow().arrow().arrow())).0,
                ),
                calendar_kind,
            ))
            .0,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
    pub unsafe fn with_plain_time(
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
        // zonedDateTime.[[epoch_nanoseconds]]).

        // (handled later in Rust, idempotent)

        let mut plain_time_obj = DirectHandle::<JSTemporalPlainTime>::new();
        rt::scoped!(CppGCManagedPtr<PlainTime>, plain_time = CppGCManagedPtr::<PlainTime>::new());
        // 6. If plainTimeLike is undefined, then
        if is_undefined_object(plain_time_like.deref_object()) {
            // a. Let epochNs be ? GetStartOfDay(timeZone, isoDateTime.[[ISODate]]).

            // (handled later in Rust, there are no steps between this and the Rust
            // call. Rust handles this by detecting a null time argument)

            // 7. Else,
        } else {
            // a. Let plainTime be ? ToTemporalTime(plainTimeLike).

            if !to_temporal_time(
                isolate,
                plain_time_like,
                MaybeDirectHandle::<Object>::new(),
                JS_TEMPORAL_ZONED_DATE_TIME_WITH_PLAIN_TIME_METHOD_NAME.p() as *const i8,
            )
            .to(&raw mut plain_time_obj)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            CppGCManagedPtr::<PlainTime>::assign_move(
                &raw mut plain_time,
                &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(plain_time_obj.arrow().arrow().arrow())).0,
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
            rt::temp!(t, CppGCManagedPtr<ZonedDateTime>);
            rt::temp!(t_2, result<UniquePtrZonedDateTime, TemporalError>);
            ZonedDateTime::with_plain_time_and_provider(
                t_2.p(),
                CppGCManagedPtr::<ZonedDateTime>::arrow({
                    *t.p() = Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow());
                    t.live()
                }),
                CppGCManagedPtr::<PlainTime>::raw(&raw mut plain_time),
                time_zone_provider(),
            );
            construct_rust_wrapping_type_result::<ZonedDateTime, Self>(isolate, t_2.live())
        }
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_WITH_PLAIN_TIME_METHOD_NAME: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.withPlainTime"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
    pub unsafe fn with_time_zone(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(timeZoneLike).
        let mut time_zone = rt::room!(TimeZone);
        move_return_on_exception!(&raw mut time_zone, to_temporal_time_zone_identifier(isolate, time_zone_like));
        // 4. Return ! CreateTemporalZonedDateTime(zonedDateTime.[[EpochNanoseconds]],
        // timeZone, zonedDateTime.[[Calendar]]).
        {
            rt::temp!(t, CppGCManagedPtr<ZonedDateTime>);
            rt::temp!(t_2, result<UniquePtrZonedDateTime, TemporalError>);
            ZonedDateTime::with_timezone_with_provider(
                t_2.p(),
                CppGCManagedPtr::<ZonedDateTime>::arrow({
                    *t.p() = Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow());
                    t.live()
                }),
                time_zone,
                time_zone_provider(),
            );
            construct_rust_wrapping_type_result::<ZonedDateTime, Self>(isolate, t_2.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(
                isolate,
                options_obj,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8
            )
        );
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        if !Maybe::<DisplayCalendar>::to(
            &get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut show_calendar,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = Precision::new();
        if !Maybe::<Precision>::to(
            &get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 7. Let showOffset be ? GetTemporalShowOffsetOption(resolvedOptions)..
        let mut show_offset = DisplayOffset::new();
        if !Maybe::<DisplayOffset>::to(
            &get_temporal_show_offset_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut show_offset,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Unset,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Let showTimeZone be
        // ? get_temporal_show_time_zone_name_option(resolvedOptions).
        let mut show_tz = DisplayTimeZone::new();
        if !Maybe::<DisplayTimeZone>::to(
            &get_temporal_show_time_zone_name_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut show_tz,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 11. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. If smallestUnit is hour, throw a RangeError exception.
        if eq_v_unit_value(&raw const smallest_unit, &Unit::HOUR) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<29>(
                            Isolate::factory(isolate),
                            rt::literal(b"smallestUnit cannot be Hour.\0"),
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
        // Rest of the steps handled in Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
        };
        generic_temporal_to_string_display_offset(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut ResultString,
                        *const ZonedDateTime,
                        u32,
                        u32,
                        u32,
                        ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            show_offset,
            show_tz,
            show_calendar,
            rust_options,
            ref_(time_zone_provider()),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.toString"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_display_offset_value(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut ResultString,
                        *const ZonedDateTime,
                        u32,
                        u32,
                        u32,
                        ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            DisplayOffset::AUTO,
            DisplayTimeZone::AUTO,
            DisplayCalendar::AUTO,
            *TO_STRING_AUTO.p(),
            ref_(time_zone_provider()),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sub-temporal.zoneddatetime.prototype.tolocalestring
        JSDateTimeFormat::temporal_zoned_date_time_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_zoned_date_time(zoned_date_time),
            locales,
            options,
            c"Temporal.ZonedDateTime.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
    pub unsafe fn now_iso(
        isolate: *mut Isolate,
        temporal_time_zone_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(UniquePtrZonedDateTime, zdt = UniquePtrZonedDateTime::new());
        if !Maybe::<UniquePtrZonedDateTime>::move_to_unique_ptr_ptr(
            &mut rt::scoped(generic_temporal_now_iso(isolate, temporal_time_zone_like)).0,
            &raw mut zdt,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        construct_rust_wrapping_type::<ZonedDateTime, Self>(isolate, &raw mut zdt)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
    pub unsafe fn round(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let zonedDateTime be the this value.
        // 2. Perform ? RequireInternalSlot(zonedDateTime,
        // [[InitializedTemporalZonedDateTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<34>(
                            Isolate::factory(isolate),
                            ROUND_TO_MISSING.p(),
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
        let factory = Isolate::factory(isolate);
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
            // c. c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(param_string), just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<27>(
                                Isolate::factory(isolate),
                                ROUND_TO_MUST_BE_OBJECT.p(),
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
            round_to = cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(round_to_obj);
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::to(&get_rounding_increment_option(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_ZONED_DATE_TIME_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                round_to,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Required,
                JS_TEMPORAL_ZONED_DATE_TIME_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time, « day »).
        if validate_temporal_unit_value(isolate, smallest_unit, UnitGroup::Time, optional::<Unit>::from_v_4(Unit::DAY))
            .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled in Rust

        let options = RoundingOptions {
            largest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
            increment: optional::<u32>::from_v_ref(rounding_increment),
        };
        let mut rounded = rt::room!(result<UniquePtrZonedDateTime, TemporalError>);
        ZonedDateTime::round_with_provider(
            &raw mut rounded,
            CppGCManagedPtr::<ZonedDateTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow())).0,
            ),
            options,
            time_zone_provider(),
        );
        let _rounded = rt::guard(&raw mut rounded);
        construct_rust_wrapping_type_result::<ZonedDateTime, Self>(isolate, &raw mut rounded)
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_ROUND_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
    pub unsafe fn add(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToZonedDateTime(add, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::add_with_provider_plain
                    as unsafe fn(
                        *mut result<UniquePtrZonedDateTime, TemporalError>,
                        *const ZonedDateTime,
                        *const Duration,
                        usize,
                        *const Provider,
                    ),
            ),
            zoned_date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_ZONED_DATE_TIME_ADD_METHOD_NAME.p() as *const i8,
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_ADD_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.add"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
    pub unsafe fn subtract(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToZonedDateTime(subtract, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::subtract_with_provider_plain
                    as unsafe fn(
                        *mut result<UniquePtrZonedDateTime, TemporalError>,
                        *const ZonedDateTime,
                        *const Duration,
                        usize,
                        *const Provider,
                    ),
            ),
            zoned_date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_ZONED_DATE_TIME_SUBTRACT_METHOD_NAME.p() as *const i8,
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_SUBTRACT_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.subtract"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
    pub unsafe fn until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::until_with_provider
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const ZonedDateTime,
                        *const ZonedDateTime,
                        DifferenceSettings,
                        *const Provider,
                    ),
            ),
            UnitGroup::DateTime,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_ZONED_DATE_TIME_UNTIL_METHOD_NAME.p() as *const i8,
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_UNTIL_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.since"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
    pub unsafe fn since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::since_with_provider
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const ZonedDateTime,
                        *const ZonedDateTime,
                        DifferenceSettings,
                        *const Provider,
                    ),
            ),
            UnitGroup::DateTime,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_ZONED_DATE_TIME_SINCE_METHOD_NAME.p() as *const i8,
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_SINCE_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.since"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.instant
    pub unsafe fn now(isolate: *mut Isolate) -> MaybeDirectHandle<Self> {
        let ns = system_utc_epoch_nanoseconds(isolate);
        {
            rt::temp!(t, result<UniquePtrInstant, TemporalError>);
            Instant::try_new(t.p(), ns);
            construct_rust_wrapping_type_result::<Instant, Self>(isolate, t.live())
        }
    }
}

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.offsetnanoseconds
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
    pub unsafe fn offset_nanoseconds(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Object> {
        let offset_ns = ZonedDateTime::offset_nanoseconds(CppGCManagedPtr::<ZonedDateTime>::arrow(
            &mut rt::scoped(Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow())).0,
        ));
        MaybeDirectHandle::from_direct_handle_number(FactoryBase::<Factory>::new_number_from_int64::<
            Isolate,
            { AllocationType::Young as u8 },
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            offset_ns,
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.epochnanoseconds
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
    pub unsafe fn epoch_nanoseconds(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<BigInt> {
        i128_to_bigint(
            isolate,
            ZonedDateTime::epoch_nanoseconds(CppGCManagedPtr::<ZonedDateTime>::arrow(
                &mut rt::scoped(Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow())).0,
            )),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.timezoneid
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
    pub unsafe fn time_zone_id(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        rt::object!(basic_string<i8>, id = <basic_string<i8>>::construct());
        if {
            rt::temp!(t, CppGCManagedPtr<ZonedDateTime>);
            let mut t_3 = rt::room!(TimeZone);
            rt::temp!(t_2, ResultString);
            rt::temp!(t_4, Maybe<basic_string<i8>>);
            extract_rust_result_string(t_4.p(), isolate, {
                TimeZone::identifier_with_provider(
                    t_2.p(),
                    {
                        *t.p() = Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow());
                        t_3 = ZonedDateTime::timezone(CppGCManagedPtr::<ZonedDateTime>::arrow(t.live()));
                        &raw const t_3
                    },
                    time_zone_provider(),
                );
                t_2.live()
            });
            !Maybe::<basic_string<i8>>::move_to(t_4.live(), id)
        } {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(id));
        MaybeDirectHandle::from_direct_handle(
            IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.offset
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
    pub unsafe fn offset(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        rt::object!(basic_string<i8>, offset = <basic_string<i8>>::construct());
        if {
            rt::temp!(t, CppGCManagedPtr<ZonedDateTime>);
            rt::temp!(t_2, ResultString);
            rt::temp!(t_3, Maybe<basic_string<i8>>);
            extract_rust_result_string(t_3.p(), isolate, {
                ZonedDateTime::offset(
                    t_2.p(),
                    CppGCManagedPtr::<ZonedDateTime>::arrow({
                        *t.p() = Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow());
                        t.live()
                    }),
                );
                t_2.live()
            });
            !Maybe::<basic_string<i8>>::move_to(t_3.live(), offset)
        } {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(offset));
        MaybeDirectHandle::from_direct_handle(
            IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
    pub unsafe fn start_of_day(isolate: *mut Isolate, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        rt::temp!(t, CppGCManagedPtr<ZonedDateTime>);
        rt::temp!(t_2, result<UniquePtrZonedDateTime, TemporalError>);
        ZonedDateTime::start_of_day_with_provider(
            t_2.p(),
            CppGCManagedPtr::<ZonedDateTime>::arrow({
                *t.p() = Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow());
                t.live()
            }),
            time_zone_provider(),
        );
        construct_rust_wrapping_type_result::<ZonedDateTime, Self>(isolate, t_2.live())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
    pub unsafe fn get_time_zone_transition(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
        direction_param_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandleJSTemporalZonedDateTime {
        // 4. If directionParam is undefined, throw a TypeError exception.
        if is_undefined_object(direction_param_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<36>(
                            Isolate::factory(isolate),
                            rt::literal(b"Must specify a direction parameter.\0"),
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
            return MaybeDirectHandleJSTemporalZonedDateTime::from_null_maybe_type(NULL_MAYBE);
        }
        // 3. If roundTo is undefined, then

        let factory = Isolate::factory(isolate);
        // 5. If directionParam is a String, then
        let direction_param: DirectHandle<JSReceiver>;
        if is_string(direction_param_obj.deref_object()) {
            // a. a. Let paramString be directionParam.
            let param_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(direction_param_obj);
            //  b. Set directionParam to OrdinaryObjectCreate(null).
            direction_param =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(directionParam, "direction",
            // paramString).
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, direction_param, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::direction_string::<Isolate>(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(param_string), just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, direction_param, factory->direction_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 6. Else,
        } else {
            // a. Set directionParam to ? GetOptionsObject(directionParam).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(direction_param_obj.deref_object()) {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_type_error_with_args_string(
                            Isolate::factory(isolate),
                            MessageTemplate::Temporal,
                            Factory::new_string_from_static_chars::<41>(
                                Isolate::factory(isolate),
                                rt::literal(b"directionParam must be object or string.\0"),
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
                return MaybeDirectHandleJSTemporalZonedDateTime::from_null_maybe_type(NULL_MAYBE);
            }
            direction_param =
                cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(direction_param_obj);
        }
        // 7. Let direction be ? GetDirectionOption(directionParam).
        let mut dir = TransitionDirection::new();
        if !Maybe::<TransitionDirection>::to(
            &get_direction_option(isolate, direction_param, GET_TIME_ZONE_TRANSITION_METHOD_NAME.p() as *const i8),
            &raw mut dir,
        ) {
            return MaybeDirectHandleJSTemporalZonedDateTime::from_null_maybe_type(NULL_MAYBE);
        }
        // Steps 8-10 handled in Rust.
        rt::scoped!(UniquePtrZonedDateTime, zdt = UniquePtrZonedDateTime::new());
        if {
            rt::temp!(t, CppGCManagedPtr<ZonedDateTime>);
            rt::temp!(t_2, result<UniquePtrZonedDateTime, TemporalError>);
            rt::temp!(t_3, Maybe<UniquePtrZonedDateTime>);
            ZonedDateTime::get_time_zone_transition_with_provider(
                t_2.p(),
                CppGCManagedPtr::<ZonedDateTime>::arrow({
                    *t.p() = Self::wrapped_rust(zoned_date_time.arrow().arrow().arrow());
                    t.live()
                }),
                dir,
                time_zone_provider(),
            );
            *t_3.p() = extract_rust_result_unique_ptr::<ZonedDateTime>(isolate, t_2.live());
            !Maybe::<UniquePtrZonedDateTime>::move_to_unique_ptr_ptr(t_3.live(), &raw mut zdt)
        } {
            return MaybeDirectHandleJSTemporalZonedDateTime::from_null_maybe_type(NULL_MAYBE);
        }
        // 11. If transition is null, return null.
        if !zdt.to_bool() {
            return MaybeDirectHandleJSTemporalZonedDateTime::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            ));
        }
        MaybeDirectHandleJSTemporalZonedDateTime::from_maybe_direct_handle::<Self>(construct_rust_wrapping_type::<
            ZonedDateTime,
            Self,
        >(isolate, &raw mut zdt))
    }
}

pub static GET_TIME_ZONE_TRANSITION_METHOD_NAME: rt::Const<[i8; 55]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.getTimeZoneTransition"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
    pub unsafe fn to_instant(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalInstant> {
        generic_to_temporal_method_val::<Self, JSTemporalInstant, ZonedDateTime, Instant>(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_instant as unsafe fn(*const ZonedDateTime) -> UniquePtrInstant),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        generic_to_temporal_method_val::<Self, JSTemporalPlainDate, ZonedDateTime, PlainDate>(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_plain_date as unsafe fn(*const ZonedDateTime) -> UniquePtrPlainDate),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
    pub unsafe fn to_plain_time(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainTime> {
        generic_to_temporal_method_val::<Self, JSTemporalPlainTime, ZonedDateTime, PlainTime>(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(ZonedDateTime::to_plain_time as unsafe fn(*const ZonedDateTime) -> UniquePtrPlainTime),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
    pub unsafe fn to_plain_date_time(
        isolate: *mut Isolate,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        generic_to_temporal_method_val::<Self, JSTemporalPlainDateTime, ZonedDateTime, PlainDateTime>(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_plain_datetime as unsafe fn(*const ZonedDateTime) -> UniquePtrPlainDateTime,
            ),
        )
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-createtemporalinstant
/// https://tc39.es/proposal-temporal/#sec-temporal-createtemporalinstant, but
/// this also performs the validity check
pub unsafe fn create_temporal_instant_with_validity_check_js_function(
    isolate: *mut Isolate,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    epoch_nanoseconds: DirectHandle<BigInt>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let mut ns = rt::room!(I128Nanoseconds);
    if !Maybe::<I128Nanoseconds>::to_ptr_2(&get_i128_from_bigint(isolate, epoch_nanoseconds), &raw mut ns) {
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    {
        rt::temp!(t, result<UniquePtrInstant, TemporalError>);
        Instant::try_new(t.p(), ns);
        construct_rust_wrapping_type_js_function_result::<Instant, JSTemporalInstant>(
            isolate,
            target,
            new_target,
            t.live(),
        )
    }
}

pub unsafe fn create_temporal_instant_with_validity_check(
    isolate: *mut Isolate,
    epoch_nanoseconds: DirectHandle<BigInt>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let ctor = JSTemporalInstant::get_constructor_target(isolate);
    create_temporal_instant_with_validity_check_js_function(
        isolate,
        ctor,
        DirectHandle::<HeapObject>::from_direct_handle_js_function(ctor),
        epoch_nanoseconds,
    )
}

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal-instant-constructor
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant
    pub unsafe fn constructor(
        isolate: *mut Isolate,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        epoch_nanoseconds_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::MethodInvokedOnWrongType,
                        FactoryBase::<Factory>::new_string_from_ascii_checked(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                            c"Temporal.Instant".as_ptr(),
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
        // 2. Let epochNanoseconds be ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle::<BigInt>::new();
        if !BigInt::from_object_direct_handle(isolate, epoch_nanoseconds_obj).to(&raw mut epoch_nanoseconds) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        create_temporal_instant_with_validity_check_js_function(isolate, target, new_target, epoch_nanoseconds)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.from
    pub unsafe fn from(isolate: *mut Isolate, item: DirectHandle<Object>) -> MaybeDirectHandle<Self> {
        let mut item_instant = DirectHandle::<Self>::new();
        if !to_temporal_instant(isolate, item, JS_TEMPORAL_INSTANT_FROM_METHOD_NAME.p() as *const i8)
            .to(&raw mut item_instant)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(item_instant)
    }
}

pub static JS_TEMPORAL_INSTANT_FROM_METHOD_NAME: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.from"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
    pub unsafe fn from_epoch_milliseconds(
        isolate: *mut Isolate,
        epoch_milliseconds: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let number be ? ToNumber(epochMilliseconds).
        let mut number = DirectHandleHeapNumber::new();
        if !Object::to_number_object_direct_handle(isolate, epoch_milliseconds).to(&raw mut number) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let ms = Object::number_value(number.deref_3());
        // 2. Set epochMilliseconds to ?NumberToBigInt(epochMilliseconds).
        //
        // Instead of allocating a BigInt, we perform the necessary check from
        // NumberToBigInt and cast:
        //
        // (NumberToBigInt) 1. If number is not an integral Number, throw a range_error
        // exception.
        if !isfinite_f64(ms)
            || !is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                0,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(ms)
            || rt::math::nearbyint(ms) != ms
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<25>(
                            Isolate::factory(isolate),
                            rt::literal(b"Expected finite integer.\0"),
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
        let ms_int: isize = rt::f64_to_isize(ms);
        // 3. Let epochNanoseconds be epochMilliseconds × ℤ(10**6).
        // 4. If IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // range_error exception.
        //
        // (Rest of the steps handled by Rust)

        {
            rt::temp!(t, result<UniquePtrInstant, TemporalError>);
            Instant::from_epoch_milliseconds(t.p(), ms_int);
            construct_rust_wrapping_type_result::<Instant, Self>(isolate, t.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
    pub unsafe fn from_epoch_nanoseconds(
        isolate: *mut Isolate,
        epoch_nanoseconds_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = DirectHandle::<BigInt>::new();
        if !BigInt::from_object_direct_handle(isolate, epoch_nanoseconds_obj).to(&raw mut epoch_nanoseconds) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // Rest of the steps handled by create_temporal_instant_with_validity_check

        create_temporal_instant_with_validity_check(isolate, epoch_nanoseconds)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
    pub unsafe fn compare(
        isolate: *mut Isolate,
        one_obj: DirectHandle<Object>,
        two_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = DirectHandle::<Self>::new();
        if !to_temporal_instant(isolate, one_obj, JS_TEMPORAL_INSTANT_COMPARE_METHOD_NAME.p() as *const i8)
            .to(&raw mut one)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut two = DirectHandle::<Self>::new();
        if !to_temporal_instant(isolate, two_obj, JS_TEMPORAL_INSTANT_COMPARE_METHOD_NAME.p() as *const i8)
            .to(&raw mut two)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        MaybeDirectHandle::from_direct_handle(direct_handle_tagged::<TaggedSmi, Smi>(
            Smi::from_int(Instant::compare(
                CppGCManagedPtr::<Instant>::arrow(&mut rt::scoped(Self::wrapped_rust(one.arrow().arrow().arrow())).0),
                CppGCManagedPtr::<Instant>::deref(&mut rt::scoped(Self::wrapped_rust(two.arrow().arrow().arrow())).0),
            ) as i32),
            isolate,
        ))
    }
}

pub static JS_TEMPORAL_INSTANT_COMPARE_METHOD_NAME: rt::Const<[i8; 25]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.compare"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
    pub unsafe fn equals(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = DirectHandle::<Self>::new();
        if !to_temporal_instant(isolate, other_obj, JS_TEMPORAL_INSTANT_EQUALS_METHOD_NAME.p() as *const i8)
            .to(&raw mut other)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let this_ns = Instant::epoch_nanoseconds(CppGCManagedPtr::<Instant>::arrow(
            &mut rt::scoped(Self::wrapped_rust(handle.arrow().arrow().arrow())).0,
        ));
        let other_ns = Instant::epoch_nanoseconds(CppGCManagedPtr::<Instant>::arrow(
            &mut rt::scoped(Self::wrapped_rust(other.arrow().arrow().arrow())).0,
        ));
        // equals() isn't exposed over FFI, but it's easy enough to do here
        // in the future we can use https://github.com/boa-dev/temporal/pull/311
        MaybeDirectHandle::from_handle::<Boolean>(FactoryBase::<Factory>::to_boolean(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            this_ns.high == other_ns.high && this_ns.low == other_ns.low,
        ))
    }
}

pub static JS_TEMPORAL_INSTANT_EQUALS_METHOD_NAME: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.equals"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
    pub unsafe fn round(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // 1. Let instant be the this value.
        // 2. Perform ? RequireInternalSlot(instant, [[InitializedTemporalInstant]]).
        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_type_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<34>(
                            Isolate::factory(isolate),
                            ROUND_TO_MISSING.p(),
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
        let mut round_to = DirectHandle::<JSReceiver>::new();
        // 4. If Type(roundTo) is String, then
        if is_string(round_to_obj.deref_object()) {
            // TODO(415359720) This could be done more efficiently, if we had better
            // get_string_option APIs
            // a. Let paramString be roundTo.
            let param_string = cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to =
                DirectHandle::<JSReceiver>::from_handle_js_object(Factory::new_js_object_with_null_proto(factory));
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Maybe::<bool>::from_just_mut(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(factory as *mut FactoryBase<Factory>)), DirectHandle::<Object>::from_direct_handle(param_string), just_move::<ShouldThrow>(ShouldThrow::ThrowOnError))), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            if !get_options_object(isolate, round_to_obj, JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME.p() as *const i8)
                .to(&raw mut round_to)
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).
        let mut rounding_increment: u32 = 0;
        if !Maybe::<u32>::to(&get_rounding_increment_option(isolate, round_to), &raw mut rounding_increment) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                round_to,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Required,
                JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let options = RoundingOptions {
            largest_unit: optional::<Unit>::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
            increment: optional::<u32>::from_v_ref(rounding_increment),
        };
        let mut rounded = rt::room!(result<UniquePtrInstant, TemporalError>);
        Instant::round(
            &raw mut rounded,
            CppGCManagedPtr::<Instant>::arrow(&mut rt::scoped(Self::wrapped_rust(handle.arrow().arrow().arrow())).0),
            options,
        );
        let _rounded = rt::guard(&raw mut rounded);
        construct_rust_wrapping_type_result::<Instant, Self>(isolate, &raw mut rounded)
    }
}

pub static JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.round"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochmilliseconds
    pub unsafe fn epoch_milliseconds(isolate: *mut Isolate, handle: DirectHandle<Self>) -> MaybeDirectHandleNumber {
        let ms = Instant::epoch_milliseconds(CppGCManagedPtr::<Instant>::arrow(
            &mut rt::scoped(Self::wrapped_rust(handle.arrow().arrow().arrow())).0,
        ));
        MaybeDirectHandleNumber::from_direct_handle(FactoryBase::<Factory>::new_number_from_int64::<
            Isolate,
            { AllocationType::Young as u8 },
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>, ms
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochnanoseconds
    pub unsafe fn epoch_nanoseconds(isolate: *mut Isolate, handle: DirectHandle<Self>) -> MaybeDirectHandle<BigInt> {
        i128_to_bigint(
            isolate,
            Instant::epoch_nanoseconds(CppGCManagedPtr::<Instant>::arrow(
                &mut rt::scoped(Self::wrapped_rust(handle.arrow().arrow().arrow())).0,
            )),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
    pub unsafe fn to_zoned_date_time_iso(
        isolate: *mut Isolate,
        instant: DirectHandle<Self>,
        time_zone_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(TimeZone);
        move_return_on_exception!(&raw mut time_zone, to_temporal_time_zone_identifier(isolate, time_zone_obj));
        {
            rt::temp!(t, CppGCManagedPtr<Instant>);
            rt::temp!(t_2, result<UniquePtrZonedDateTime, TemporalError>);
            Instant::to_zoned_date_time_iso_with_provider(
                t_2.p(),
                CppGCManagedPtr::<Instant>::arrow({
                    *t.p() = Self::wrapped_rust(instant.arrow().arrow().arrow());
                    t.live()
                }),
                time_zone,
                time_zone_provider(),
            );
            construct_rust_wrapping_type_result::<ZonedDateTime, JSTemporalZonedDateTime>(isolate, t_2.live())
        }
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
    pub unsafe fn to_string(
        isolate: *mut Isolate,
        instant: DirectHandle<Self>,
        options_obj: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // 3. Set options to ? GetOptionsObject(options).
        let mut options = DirectHandle::<JSReceiver>::new();
        assign_return_on_exception_4!(
            &raw mut options,
            get_options_object(isolate, options_obj, JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p() as *const i8)
        );
        // 5. Let digits be ?
        // get_temporal_fractional_second_digits_option(resolvedOptions).

        let mut digits = Precision::new();
        if !Maybe::<Precision>::to(
            &get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut digits,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = RoundingMode::new();
        if !Maybe::<RoundingMode>::to(
            &get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut rounding_mode,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional::<Unit>::new();
        if !Maybe::<optional<Unit>>::to_optional_ptr(
            &get_temporal_unit_valued_option(
                isolate,
                options,
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::smallest_unit_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                )),
                DefaultValue::Unset,
                JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p() as *const i8,
            ),
            &raw mut smallest_unit,
        ) {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let timeZone be ? Get(resolvedOptions, "timeZone").
        let mut time_zone = DirectHandle::<Object>::new();
        //  Let val be ? Get(temporalDurationLike, fieldName).
        if !JSReceiver::get_property(
            isolate,
            options,
            DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::time_zone_string::<Isolate>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            )),
        )
        .to_direct_handle(&raw mut time_zone)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        if validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional::<Unit>::from_nullopt_t(NULLOPT),
        )
        .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. If smallestUnit is hour, throw a RangeError exception.
        if eq_v_unit_value(&raw const smallest_unit, &Unit::HOUR) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_internalized_string(
                        Isolate::factory(isolate),
                        MessageTemplate::PropertyValueOutOfRange,
                        FactoryBase::<Factory>::smallest_unit_string(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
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
        let mut tz_for_passing = optional::<TimeZone>::new();
        // 11. If timeZone is not undefined, then
        if !is_undefined_object(time_zone.deref_object()) {
            let mut rust_time_zone = rt::room!(TimeZone);
            // a. Set timeZone to ? ToTemporalTimeZoneIdentifier(timeZone).
            if !Maybe::<TimeZone>::move_to_time_zone(
                &mut to_temporal_time_zone_identifier(isolate, time_zone),
                &raw mut rust_time_zone,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            optional::<TimeZone>::assign_v_2(&raw mut tz_for_passing, &raw mut rust_time_zone);
        }
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional::<RoundingMode>::from_v_ref(rounding_mode),
        };
        generic_temporal_to_string_time_zone(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider
                    as unsafe fn(
                        *mut ResultString,
                        *const Instant,
                        optional<TimeZone>,
                        ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            tz_for_passing,
            rust_options,
            ref_(time_zone_provider()),
        )
    }
}

pub static JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.toString"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
    pub unsafe fn to_json(isolate: *mut Isolate, instant: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_nullopt_t(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider
                    as unsafe fn(
                        *mut ResultString,
                        *const Instant,
                        optional<TimeZone>,
                        ToStringRoundingOptions,
                        *const Provider,
                    ),
            ),
            NULLOPT,
            *TO_STRING_AUTO.p(),
            ref_(time_zone_provider()),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: *mut Isolate,
        instant: DirectHandle<Self>,
        locales: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sub-temporal.instant.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::<JSReceiver>::from_direct_handle_js_temporal_instant(instant),
            locales,
            options,
            RequiredOption::Any,
            DefaultsOption::All,
            c"Temporal.Instant.prototype.toLocaleString".as_ptr(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
    pub unsafe fn add(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !to_temporal_duration(isolate, temporal_duration_like, JS_TEMPORAL_INSTANT_ADD_METHOD_NAME.p() as *const i8)
            .to(&raw mut other_duration)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut added = rt::room!(result<UniquePtrInstant, TemporalError>);
        Instant::add(
            &raw mut added,
            CppGCManagedPtr::<Instant>::arrow(&mut rt::scoped(Self::wrapped_rust(handle.arrow().arrow().arrow())).0),
            CppGCManagedPtr::<Duration>::deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
            ),
        );
        let _added = rt::guard(&raw mut added);
        construct_rust_wrapping_type_result::<Instant, Self>(isolate, &raw mut added)
    }
}

pub static JS_TEMPORAL_INSTANT_ADD_METHOD_NAME: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
    pub unsafe fn subtract(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = DirectHandle::<JSTemporalDuration>::new();
        if !to_temporal_duration(
            isolate,
            temporal_duration_like,
            JS_TEMPORAL_INSTANT_SUBTRACT_METHOD_NAME.p() as *const i8,
        )
        .to(&raw mut other_duration)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut subtracted = rt::room!(result<UniquePtrInstant, TemporalError>);
        Instant::subtract(
            &raw mut subtracted,
            CppGCManagedPtr::<Instant>::arrow(&mut rt::scoped(Self::wrapped_rust(handle.arrow().arrow().arrow())).0),
            CppGCManagedPtr::<Duration>::deref(
                &mut rt::scoped(JSTemporalDuration::wrapped_rust(other_duration.arrow().arrow().arrow())).0,
            ),
        );
        let _subtracted = rt::guard(&raw mut subtracted);
        construct_rust_wrapping_type_result::<Instant, Self>(isolate, &raw mut subtracted)
    }
}

pub static JS_TEMPORAL_INSTANT_SUBTRACT_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.subtract"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
    pub unsafe fn until(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_2::<Self, Instant>(
            isolate,
            rt::MemberFn::new(
                Instant::until
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const Instant,
                        *const Instant,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_INSTANT_UNTIL_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_INSTANT_UNTIL_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.until"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
    pub unsafe fn since(
        isolate: *mut Isolate,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object>,
        options: DirectHandle<Object>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_2::<Self, Instant>(
            isolate,
            rt::MemberFn::new(
                Instant::since
                    as unsafe fn(
                        *mut result<UniquePtrDuration, TemporalError>,
                        *const Instant,
                        *const Instant,
                        DifferenceSettings,
                    ),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_INSTANT_SINCE_METHOD_NAME.p() as *const i8,
        )
    }
}

pub static JS_TEMPORAL_INSTANT_SINCE_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.since"));

/// https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
pub unsafe fn js_temporal_now_time_zone_id(isolate: *mut Isolate) -> MaybeDirectHandle<String> {
    // 1. Return SystemTimeZoneIdentifier().

    rt::object!(basic_string<i8>, tz_str = Intl::default_time_zone());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    IncrementalStringBuilder::append_string(builder, <basic_string<i8>>::to_string_view(tz_str));
    MaybeDirectHandle::from_direct_handle(
        IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError).to_handle_checked(),
    )
}
