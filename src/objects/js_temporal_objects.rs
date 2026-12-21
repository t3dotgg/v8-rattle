// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-objects-inl.h, src/objects/js-temporal-objects.cc, src/objects/js-temporal-objects.h

use std::marker::PhantomData;
use crate::include::v8_maybe;
use crate::include::v8_internal::ManagedTypeId;
use crate::include::v8_maybe::{
    Maybe, MaybeVoid, NULL_MAYBE, NewWithZone, NullMaybeType, just, just_2, just_3, just_4, just_5, just_copy,
    just_copy_3, just_copy_4, just_copy_5, just_void,
};
use crate::lib::optional;
use crate::lib::absl::numeric::int128::{Int128, Uint128, uint128_high64, uint128_low64};
use crate::lib::absl::numeric::int128_have_intrinsic::mul;
use crate::lib::algorithm::{clamp, transform};
use crate::lib::array::{array, to_array_2, to_array_3, to_array_4};
use crate::lib::ctype::tolower;
use crate::lib::functional::{__policy_storage, function_15, function_16, function_5};
use crate::lib::math::{isfinite_f64, isinf_f64, isnan_f64};
use crate::lib::memory::{OperatorDelete, default_delete, shared_ptr, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalDestructBaseTrue, OptionalMoveBaseTrue, OptionalOwnedRelativeTo, OptionalStringBasicString,
    __optional_copy_assign_base, __optional_copy_base, __optional_destruct_base, __optional_move_assign_base,
    __optional_move_base, __optional_storage_base, make_optional, nullopt_t, optional_2, optional_3,
};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::string_view::{string_view, u16string_view};
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::AnyCalendarKind::AnyCalendarKind;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ArithmeticOverflow::ArithmeticOverflow;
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
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Precision::Precision;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Provider::Provider;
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
    Ok, ResultDuration, ResultInstant, ResultParsedDate, ResultParsedDateTime, ResultParsedZonedDateTime, ResultPlainDate, ResultPlainDateTime,
ResultPlainMonthDay, ResultPlainTime, ResultPlainYearMonth, ResultZonedDateTime, result};
use crate::lib::variant::{
    AccessUnion, GetAltUnion, GetAltUnion_2, UnionTriviallyAvailable_3, VariantString, VariantTimeZone, __traits_2,
    variant_3,
};
use crate::src::api::api::{Utils, to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag};
use crate::src::base::flags;
use crate::src::base::flags::{BytecodeGraphBuilderFlags, bitand_4};
use crate::src::base::logging::check;
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{
    Check, DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, ShouldThrow, ToPrimitiveHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::lib::array::to_array;
use crate::src::copies::lib::functional::{ref_, reference_wrapper};
use crate::src::copies::lib::optional::{eq_value_unit, eq_value_unit_value};
use crate::src::execution::isolate::{
    Isolate, assign_return_on_exception, assign_return_on_exception_2, assign_return_on_exception_4,
    assign_return_on_exception_5, assign_return_on_exception_6, move_return_on_exception, move_return_on_exception_2,
    return_on_exception, throw_new_error, throw_new_error_2, throw_new_error_3,
};
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::init::v8::V8;
use crate::src::objects::{casting, heap_object, instance_type};
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{
    HeapObject, is_js_receiver, is_js_temporal_duration, is_js_temporal_instant, is_string,
};
use crate::src::objects::instance_type::{
    is_js_temporal_plain_date, is_js_temporal_plain_date_time, is_js_temporal_plain_month_day,
    is_js_temporal_plain_time, is_js_temporal_plain_year_month, is_js_temporal_zoned_date_time,
};
use crate::src::objects::intl_objects::Intl;
use crate::src::objects::js_date_time_format::{DefaultsOption, JSDateTimeFormat, RequiredOption};
use crate::src::objects::js_duration_format::JSDurationFormat;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_temporal_helpers::{DurationRecord, TimeDurationRecord};
use crate::src::objects::js_temporal_zoneinfo64::ZoneInfo64Provider;
use crate::src::objects::managed::{CppGCManaged, CppGCManagedPtr};
use crate::src::objects::map::Map;
use crate::src::objects::object_predicates::{is_heap_object, is_heap_object_heap_object, is_number};
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::{Boolean, Null, Oddball};
use crate::src::objects::oddball_predicates::{is_undefined, is_undefined_object};
use crate::src::objects::option_utils::{get_options_object, get_string_option_string_view_2};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatContent, String};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::{Number, Union};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use rt::{Place as _, Ptr, Text as _};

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

rt::derives!(JSTemporalDuration, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalInstant {
    pub base: JSObject,
    pub instant: TaggedMember<CppGCManaged<Instant>>,
}

rt::derives!(JSTemporalInstant, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainDate {
    pub base: JSObject,
    pub date: TaggedMember<CppGCManaged<PlainDate>>,
}

rt::derives!(JSTemporalPlainDate, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainDateTime {
    pub base: JSObject,
    pub date_time: TaggedMember<CppGCManaged<PlainDateTime>>,
}

rt::derives!(JSTemporalPlainDateTime, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainMonthDay {
    pub base: JSObject,
    pub month_day: TaggedMember<CppGCManaged<PlainMonthDay>>,
}

rt::derives!(JSTemporalPlainMonthDay, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainTime {
    pub base: JSObject,
    pub time: TaggedMember<CppGCManaged<PlainTime>>,
}

rt::derives!(JSTemporalPlainTime, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalPlainYearMonth {
    pub base: JSObject,
    pub year_month: TaggedMember<CppGCManaged<PlainYearMonth>>,
}

rt::derives!(JSTemporalPlainYearMonth, base: JSObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSTemporalZonedDateTime {
    pub base: JSObject,
    pub zoned_date_time: TaggedMember<CppGCManaged<ZonedDateTime>>,
}

rt::derives!(JSTemporalZonedDateTime, base: JSObject);

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn instant(&self) -> Tagged<CppGCManaged<Instant>> { self.instant.load() }

    #[inline]
    pub unsafe fn set_instant(&self, value: Tagged<CppGCManaged<Instant>>, mode: WriteBarrierMode) {
        self.instant.store(self.base.base.base.p(), value, mode);
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn duration(&self) -> Tagged<CppGCManaged<Duration>> { self.duration.load() }

    #[inline]
    pub unsafe fn set_duration(&self, value: Tagged<CppGCManaged<Duration>>, mode: WriteBarrierMode) {
        self.duration.store(self.base.base.base.p(), value, mode);
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn date(&self) -> Tagged<CppGCManaged<PlainDate>> { self.date.load() }

    #[inline]
    pub unsafe fn set_date(&self, value: Tagged<CppGCManaged<PlainDate>>, mode: WriteBarrierMode) {
        self.date.store(self.base.base.base.p(), value, mode);
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn date_time(&self) -> Tagged<CppGCManaged<PlainDateTime>> { self.date_time.load() }

    #[inline]
    pub unsafe fn set_date_time(&self, value: Tagged<CppGCManaged<PlainDateTime>>, mode: WriteBarrierMode) {
        self.date_time.store(self.base.base.base.p(), value, mode);
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn month_day(&self) -> Tagged<CppGCManaged<PlainMonthDay>> { self.month_day.load() }

    #[inline]
    pub unsafe fn set_month_day(&self, value: Tagged<CppGCManaged<PlainMonthDay>>, mode: WriteBarrierMode) {
        self.month_day.store(self.base.base.base.p(), value, mode);
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn set_time(&self, value: Tagged<CppGCManaged<PlainTime>>, mode: WriteBarrierMode) {
        self.time.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn time(&self) -> Tagged<CppGCManaged<PlainTime>> { self.time.load() }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn set_year_month(&self, value: Tagged<CppGCManaged<PlainYearMonth>>, mode: WriteBarrierMode) {
        self.year_month.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn year_month(&self) -> Tagged<CppGCManaged<PlainYearMonth>> { self.year_month.load() }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn set_zoned_date_time(&self, value: Tagged<CppGCManaged<ZonedDateTime>>, mode: WriteBarrierMode) {
        self.zoned_date_time.store(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn zoned_date_time(&self) -> Tagged<CppGCManaged<ZonedDateTime>> { self.zoned_date_time.load() }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.native_context().temporal_duration_function(),
            ),
            isolate,
        )
    }
}

rt::forward!(JSTemporalDuration as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(isolate.native_context().temporal_instant_function()),
            isolate,
        )
    }
}

rt::forward!(JSTemporalInstant as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.native_context().temporal_plain_date_function(),
            ),
            isolate,
        )
    }
}

rt::forward!(JSTemporalPlainDate as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.native_context().temporal_plain_date_time_function(),
            ),
            isolate,
        )
    }
}

rt::forward!(JSTemporalPlainDateTime as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.native_context().temporal_plain_month_day_function(),
            ),
            isolate,
        )
    }
}

rt::forward!(JSTemporalPlainMonthDay as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.native_context().temporal_plain_time_function(),
            ),
            isolate,
        )
    }
}

rt::forward!(JSTemporalPlainTime as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.native_context().temporal_plain_year_month_function(),
            ),
            isolate,
        )
    }
}

rt::forward!(JSTemporalPlainYearMonth as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> {
        <DirectHandle<JSFunction>>::with_object(
            cast::<JSFunction, JSFunction, _, Tagged<JSFunction>>(
                isolate.native_context().temporal_zoned_date_time_function(),
            ),
            isolate,
        )
    }
}

rt::forward!(JSTemporalZonedDateTime as GetConstructorTarget: get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction> = Self::get_constructor_target);

impl JSTemporalInstant {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<Instant>>) {
        self.set_instant(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<Instant> {
        self.instant().ptr::<{ TypeIdForManagedInstant::VALUE as u32 }>()
    }
}

impl JSTemporalDuration {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<Duration>>) {
        self.set_duration(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<Duration> {
        self.duration().ptr::<{ TypeIdForManagedDuration::VALUE as u32 }>()
    }
}

impl JSTemporalPlainDate {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<PlainDate>>) {
        self.set_date(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<PlainDate> {
        self.date().ptr::<{ TypeIdForManagedPlainDate::VALUE as u32 }>()
    }
}

impl JSTemporalPlainDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<PlainDateTime>>) {
        self.set_date_time(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<PlainDateTime> {
        self.date_time().ptr::<{ TypeIdForManagedPlainDateTime::VALUE as u32 }>()
    }
}

impl JSTemporalPlainMonthDay {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<PlainMonthDay>>) {
        self.set_month_day(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<PlainMonthDay> {
        self.month_day().ptr::<{ TypeIdForManagedPlainMonthDay::VALUE as u32 }>()
    }
}

impl JSTemporalPlainTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<PlainTime>>) {
        self.set_time(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<PlainTime> {
        self.time().ptr::<{ TypeIdForManagedPlainTime::VALUE as u32 }>()
    }
}

impl JSTemporalPlainYearMonth {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<PlainYearMonth>>) {
        self.set_year_month(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<PlainYearMonth> {
        self.year_month().ptr::<{ TypeIdForManagedPlainYearMonth::VALUE as u32 }>()
    }
}

impl JSTemporalZonedDateTime {
    #[inline]
    pub unsafe fn initialize_with_wrapped_rust_value(&self, handle: Tagged<CppGCManaged<ZonedDateTime>>) {
        self.set_zoned_date_time(handle, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn wrapped_rust(&self) -> CppGCManagedPtr<ZonedDateTime> {
        self.zoned_date_time().ptr::<{ TypeIdForManagedZonedDateTime::VALUE as u32 }>()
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
pub unsafe fn time_zone_provider() -> Ptr<Provider> { ZoneInfo64Provider::singleton().provider() }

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
    ret: Ptr<result<T, TemporalError>>,
    isolate: Ptr<Isolate>,
    mut string: DirectHandle<String>,
    utf8_fn: Ptr<function_5<*mut result<T, TemporalError>, *const __policy_storage, *mut string_view>>,
    utf16_fn: Ptr<function_5<*mut result<T, TemporalError>, *const __policy_storage, *mut u16string_view>>,
) {
    string = String::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
    if flat.is_one_byte() {
        let content = flat.to_one_byte_vector();
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::with_value(content.data().cast(), content.size());
        utf8_fn.call(ret, view);
    } else {
        let content = flat.to_uc16_vector();
        let view = u16string_view::with_value(content.data(), content.size());
        utf16_fn.call(ret, view);
    }
}

pub trait New: Sized {
    unsafe fn new(p1: NullMaybeType) -> Self;
}

/// Take a Rust Result and turn it into a Maybe, suitable for use
/// with error handling macros.
///
/// Note that a lot of the types returned by Rust code prefer
/// move semantics, try using MOVE_RETURN_ON_EXCEPTION
pub unsafe fn extract_rust_result<ContainedValue: Copy, T: Copy, U: Copy>(
    isolate: Ptr<Isolate>,
    rust_result: Ptr<
        result<ContainedValue, TemporalError, variant_3<__traits_2<Ok<ContainedValue>, Err<TemporalError>>, T>>,
    >,
) -> Maybe<ContainedValue>
where
    AccessUnion: GetAltUnion_2<T, 1, Err<TemporalError>, T, U> + GetAltUnion<T, 0, Ok<ContainedValue>, T>,
    Maybe<ContainedValue>: New,
    __optional_move_assign_base<ContainedValue>: optional::New,
{
    if rust_result.is_err() {
        let err = *Ptr::to(&mut rust_result.err::<U>()).value_move_2();
        let mut msg = Handle_2::<String>::new();
        if err.msg.base.has_value_2() {
            let success = isolate
                .factory()
                .new_string_from_utf8(*err.msg.value_mut_2(), AllocationType::Young)
                .to_handle(msg.p());
            if !success {
                msg = isolate.factory().new_string_from_static_chars::<13>(
                    Ptr::new(rt::literal(b"(utf8 error)\0")),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = isolate.factory().new_string_from_static_chars::<19>(
                Ptr::new(rt::literal(b"Unspecified error.\0")),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_string_handle(MessageTemplate::Temporal, msg)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
            TemporalRsErrorKind::RANGE => {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_range_error_with_args_string_handle(MessageTemplate::Temporal, msg)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
            TemporalRsErrorKind::SYNTAX => {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_syntax_error_with_args_handle(MessageTemplate::Temporal, msg)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_error_with_2_args(
                                MessageTemplate::TemporalWithArg,
                                isolate.factory().new_string_from_static_chars::<16>(
                                    Ptr::new(rt::literal(b"Internal error:\0")),
                                    AllocationType::Young,
                                ),
                                msg,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return <Maybe<ContainedValue> as New>::new(NULL_MAYBE);
            }
        }
    }
    just(*Ptr::to(&mut rust_result.ok_2()).value_move())
}

pub unsafe fn extract_rust_result_string(
    ret: Ptr<Maybe<string>>,
    isolate: Ptr<Isolate>,
    rust_result: Ptr<result<string, TemporalError, VariantString>>,
) {
    if rust_result.is_err() {
        let err = *Ptr::to(&mut rust_result.err::<()>()).value_move_2();
        let mut msg = Handle_2::<String>::new();
        if err.msg.base.has_value_2() {
            let success = isolate
                .factory()
                .new_string_from_utf8(*err.msg.value_mut_2(), AllocationType::Young)
                .to_handle(msg.p());
            if !success {
                msg = isolate.factory().new_string_from_static_chars::<13>(
                    Ptr::new(rt::literal(b"(utf8 error)\0")),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = isolate.factory().new_string_from_static_chars::<19>(
                Ptr::new(rt::literal(b"Unspecified error.\0")),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                throw_new_error!(isolate, new_type_error_with_args_string_handle(MessageTemplate::Temporal, msg), ret);
            }
            TemporalRsErrorKind::RANGE => {
                throw_new_error!(isolate, new_range_error_with_args_string_handle(MessageTemplate::Temporal, msg), ret);
            }
            TemporalRsErrorKind::SYNTAX => {
                throw_new_error!(isolate, new_syntax_error_with_args_handle(MessageTemplate::Temporal, msg), ret);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_error_with_2_args(
                                MessageTemplate::TemporalWithArg,
                                isolate.factory().new_string_from_static_chars::<16>(
                                    Ptr::new(rt::literal(b"Internal error:\0")),
                                    AllocationType::Young,
                                ),
                                msg,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
                return;
            }
        }
    }
    rt::object!(OptionalStringBasicString, t = rust_result.ok());
    just_5(ret, t.value_move());
}

pub unsafe fn extract_rust_result_unique_ptr<T: Copy>(
    isolate: Ptr<Isolate>,
    rust_result: Ptr<result<unique_ptr<T, default_delete<T>>, TemporalError>>,
) -> Maybe<unique_ptr<T, default_delete<T>>>
where
    optional::optional<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
{
    if rust_result.is_err() {
        let err = *Ptr::to(&mut rust_result.err::<()>()).value_move_2();
        let mut msg = Handle_2::<String>::new();
        if err.msg.base.has_value_2() {
            let success = isolate
                .factory()
                .new_string_from_utf8(*err.msg.value_mut_2(), AllocationType::Young)
                .to_handle(msg.p());
            if !success {
                msg = isolate.factory().new_string_from_static_chars::<13>(
                    Ptr::new(rt::literal(b"(utf8 error)\0")),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = isolate.factory().new_string_from_static_chars::<19>(
                Ptr::new(rt::literal(b"Unspecified error.\0")),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_type_error_with_args_string_handle(MessageTemplate::Temporal, msg)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return Maybe::<unique_ptr<T, default_delete<T>>>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
            }
            TemporalRsErrorKind::RANGE => {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_range_error_with_args_string_handle(MessageTemplate::Temporal, msg)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return Maybe::<unique_ptr<T, default_delete<T>>>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
            }
            TemporalRsErrorKind::SYNTAX => {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_syntax_error_with_args_handle(MessageTemplate::Temporal, msg)
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return Maybe::<unique_ptr<T, default_delete<T>>>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_error_with_2_args(
                                MessageTemplate::TemporalWithArg,
                                isolate.factory().new_string_from_static_chars::<16>(
                                    Ptr::new(rt::literal(b"Internal error:\0")),
                                    AllocationType::Young,
                                ),
                                msg,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return Maybe::<unique_ptr<T, default_delete<T>>>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
            }
        }
    }
    rt::object!(
        optional::optional<
            unique_ptr<T, default_delete<T>>,
            __optional_move_base<
                unique_ptr<T, default_delete<T>>,
                __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
            >,
        >,
        t = rust_result.ok()
    );
    just_2(t.value_move())
}

pub unsafe fn extract_rust_result_owned_relative_to(
    isolate: Ptr<Isolate>,
    rust_result: Ptr<result<OwnedRelativeTo, TemporalError>>,
) -> Maybe<OwnedRelativeTo> {
    if rust_result.is_err() {
        let err = *Ptr::to(&mut rust_result.err::<()>()).value_move_2();
        let mut msg = Handle_2::<String>::new();
        if err.msg.base.has_value_2() {
            let success = isolate
                .factory()
                .new_string_from_utf8(*err.msg.value_mut_2(), AllocationType::Young)
                .to_handle(msg.p());
            if !success {
                msg = isolate.factory().new_string_from_static_chars::<13>(
                    Ptr::new(rt::literal(b"(utf8 error)\0")),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = isolate.factory().new_string_from_static_chars::<19>(
                Ptr::new(rt::literal(b"Unspecified error.\0")),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                throw_new_error_3!(isolate, new_type_error_with_args_string_handle(MessageTemplate::Temporal, msg));
            }
            TemporalRsErrorKind::RANGE => {
                throw_new_error_3!(isolate, new_range_error_with_args_string_handle(MessageTemplate::Temporal, msg));
            }
            TemporalRsErrorKind::SYNTAX => {
                throw_new_error_3!(isolate, new_syntax_error_with_args_handle(MessageTemplate::Temporal, msg));
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                throw_new_error_2!(
                    isolate,
                    new_error_with_2_args(
                        MessageTemplate::TemporalWithArg,
                        isolate.factory().new_string_from_static_chars::<16>(
                            Ptr::new(rt::literal(b"Internal error:\0")),
                            AllocationType::Young
                        ),
                        msg
                    )
                );
            }
        }
    }
    rt::object!(OptionalOwnedRelativeTo, t = rust_result.ok());
    just_2(t.value_move())
}

pub unsafe fn extract_rust_result_time_zone(
    isolate: Ptr<Isolate>,
    rust_result: Ptr<result<TimeZone, TemporalError, VariantTimeZone>>,
) -> Maybe<TimeZone> {
    if rust_result.is_err() {
        let err =
            *Ptr::to(&mut rust_result.err::<UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>>()).value_move_2();
        let mut msg = Handle_2::<String>::new();
        if err.msg.base.has_value_2() {
            let success = isolate
                .factory()
                .new_string_from_utf8(*err.msg.value_mut_2(), AllocationType::Young)
                .to_handle(msg.p());
            if !success {
                msg = isolate.factory().new_string_from_static_chars::<13>(
                    Ptr::new(rt::literal(b"(utf8 error)\0")),
                    AllocationType::Young,
                );
            }
        } else {
            // We need to have *some* message here even if Rust doesn't have one
            msg = isolate.factory().new_string_from_static_chars::<19>(
                Ptr::new(rt::literal(b"Unspecified error.\0")),
                AllocationType::Young,
            );
        }
        match err.kind.to_error_kind_value() {
            TemporalRsErrorKind::TYPE => {
                throw_new_error_2!(isolate, new_type_error_with_args_string_handle(MessageTemplate::Temporal, msg));
            }
            TemporalRsErrorKind::RANGE => {
                throw_new_error_2!(isolate, new_range_error_with_args_string_handle(MessageTemplate::Temporal, msg));
            }
            TemporalRsErrorKind::SYNTAX => {
                throw_new_error_2!(isolate, new_syntax_error_with_args_handle(MessageTemplate::Temporal, msg));
            }
            _ => {
                // These cases shouldn't happen; the spec doesn't currently trigger
                // these errors
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_error_with_2_args(
                                MessageTemplate::TemporalWithArg,
                                isolate.factory().new_string_from_static_chars::<16>(
                                    Ptr::new(rt::literal(b"Internal error:\0")),
                                    AllocationType::Young,
                                ),
                                msg,
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
            }
        }
    }
    just_4(Ptr::to(&mut rust_result.ok_time_zone()).value_move_2())
}

/// Helper function to construct a js_type that wraps a RustType (infallible)
pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_duration(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<Duration, default_delete<Duration>>>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<Duration>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<Duration>>>::from_handle(CppGCManaged::<Duration>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalDuration>>::from_handle(cast::<
        JSTemporalDuration,
        JSObject,
        _,
        Handle_2<JSTemporalDuration>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_instant(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<Instant, default_delete<Instant>>>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<Instant>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<Instant>>>::from_handle(CppGCManaged::<Instant>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalInstant>>::from_handle(cast::<
        JSTemporalInstant,
        JSObject,
        _,
        Handle_2<JSTemporalInstant>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_plain_date(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<PlainDate, default_delete<PlainDate>>>,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<PlainDate>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<PlainDate>>>::from_handle(CppGCManaged::<PlainDate>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalPlainDate>>::from_handle(cast::<
        JSTemporalPlainDate,
        JSObject,
        _,
        Handle_2<JSTemporalPlainDate>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_plain_date_time(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<PlainDateTime>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<PlainDateTime>>>::from_handle(CppGCManaged::<PlainDateTime>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalPlainDateTime>>::from_handle(cast::<
        JSTemporalPlainDateTime,
        JSObject,
        _,
        Handle_2<JSTemporalPlainDateTime>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_plain_month_day(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<PlainMonthDay>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<PlainMonthDay>>>::from_handle(CppGCManaged::<PlainMonthDay>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalPlainMonthDay>>::from_handle(cast::<
        JSTemporalPlainMonthDay,
        JSObject,
        _,
        Handle_2<JSTemporalPlainMonthDay>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_plain_time(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<PlainTime, default_delete<PlainTime>>>,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<PlainTime>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<PlainTime>>>::from_handle(CppGCManaged::<PlainTime>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalPlainTime>>::from_handle(cast::<
        JSTemporalPlainTime,
        JSObject,
        _,
        Handle_2<JSTemporalPlainTime>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_plain_year_month(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<PlainYearMonth>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<PlainYearMonth>>>::from_handle(CppGCManaged::<PlainYearMonth>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalPlainYearMonth>>::from_handle(cast::<
        JSTemporalPlainYearMonth,
        JSObject,
        _,
        Handle_2<JSTemporalPlainYearMonth>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

pub unsafe fn construct_rust_wrapping_type_js_function_js_temporal_zoned_date_time(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_value: Ptr<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // CppGCManaged requires shared ownership
    rt::scoped!(shared_ptr<ZonedDateTime>, rust_shared = shared_ptr::from_unique_ptr(rust_value));
    let managed = <DirectHandle<CppGCManaged<ZonedDateTime>>>::from_handle(CppGCManaged::<ZonedDateTime>::create(
        isolate,
        0,
        shared_ptr::new_copy(rust_shared),
        AllocationType::Young,
    ));
    let new_target_receiver = cast::<JSReceiver, HeapObject, _, DirectHandle<JSReceiver>>(new_target);
    let mut map = <DirectHandle<Map>>::new();
    if !JSFunction::get_derived_map(isolate, target, new_target_receiver).to_direct_handle_direct_handle_ptr(map.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let object = <DirectHandle<JSTemporalZonedDateTime>>::from_handle(cast::<
        JSTemporalZonedDateTime,
        JSObject,
        _,
        Handle_2<JSTemporalZonedDateTime>,
    >(
        isolate.factory().new_fast_or_slow_js_object_from_map(map),
    ));
    object.initialize_with_wrapped_rust_value(managed.deref());
    MaybeDirectHandle::from_direct_handle(object)
}

rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<Duration, JSTemporalDuration>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<Duration, default_delete<Duration>>>) -> MaybeDirectHandle<JSTemporalDuration> = construct_rust_wrapping_type_js_function_js_temporal_duration);
rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<Instant, JSTemporalInstant>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<Instant, default_delete<Instant>>>) -> MaybeDirectHandle<JSTemporalInstant> = construct_rust_wrapping_type_js_function_js_temporal_instant);
rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<PlainDate, JSTemporalPlainDate>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<PlainDate, default_delete<PlainDate>>>) -> MaybeDirectHandle<JSTemporalPlainDate> = construct_rust_wrapping_type_js_function_js_temporal_plain_date);
rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<PlainDateTime, JSTemporalPlainDateTime>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<PlainDateTime, default_delete<PlainDateTime>>>) -> MaybeDirectHandle<JSTemporalPlainDateTime> = construct_rust_wrapping_type_js_function_js_temporal_plain_date_time);
rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<PlainMonthDay, JSTemporalPlainMonthDay>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<PlainMonthDay, default_delete<PlainMonthDay>>>) -> MaybeDirectHandle<JSTemporalPlainMonthDay> = construct_rust_wrapping_type_js_function_js_temporal_plain_month_day);
rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<PlainTime, JSTemporalPlainTime>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<PlainTime, default_delete<PlainTime>>>) -> MaybeDirectHandle<JSTemporalPlainTime> = construct_rust_wrapping_type_js_function_js_temporal_plain_time);
rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<PlainYearMonth, JSTemporalPlainYearMonth>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<PlainYearMonth, default_delete<PlainYearMonth>>>) -> MaybeDirectHandle<JSTemporalPlainYearMonth> = construct_rust_wrapping_type_js_function_js_temporal_plain_year_month);
rt::forward!(Ptr<Isolate> as ConstructRustWrappingType<ZonedDateTime, JSTemporalZonedDateTime>: construct_rust_wrapping_type(isolate: Self, target: DirectHandle<JSFunction>, new_target: DirectHandle<HeapObject>, rust_value: Ptr<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>) -> MaybeDirectHandle<JSTemporalZonedDateTime> = construct_rust_wrapping_type_js_function_js_temporal_zoned_date_time);

pub trait ConstructRustWrappingType<T, JSType>: Sized {
    unsafe fn construct_rust_wrapping_type(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        rust_value: Ptr<unique_ptr<T, default_delete<T>>>,
    ) -> MaybeDirectHandle<JSType>;
}

/// Helper function to construct a js_type that wraps a RustType (fallible)
pub unsafe fn construct_rust_wrapping_type_js_function_result<JSType: Copy, T: Copy>(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    rust_result: Ptr<result<unique_ptr<T, default_delete<T>>, TemporalError>>,
) -> MaybeDirectHandle<JSType>
where
    optional::optional<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    T: OperatorDelete,
    Ptr<Isolate>: ConstructRustWrappingType<T, JSType>,
{
    rt::scoped!(unique_ptr<T, default_delete<T>>, rust_value = unique_ptr::<T, default_delete<T>>::from_ptrrtcvoid(Ptr::null()));
    // DCHECK((isolate)->has_exception());
    move_return_on_exception!(rust_value.p(), extract_rust_result_unique_ptr(isolate, rust_result));
    <Ptr<Isolate> as ConstructRustWrappingType<T, JSType>>::construct_rust_wrapping_type(
        isolate,
        target,
        new_target,
        rust_value.p(),
    )
}

pub trait GetConstructorTarget: Sized {
    unsafe fn get_constructor_target(isolate: Ptr<Isolate>) -> DirectHandle<JSFunction>;
}

/// Most of the time you just need js_type's constructor as the target,
/// these helpers let you skip passing the argument
pub unsafe fn construct_rust_wrapping_type<JSType: Copy, T: Copy>(
    isolate: Ptr<Isolate>,
    rust_value: Ptr<unique_ptr<T, default_delete<T>>>,
) -> MaybeDirectHandle<JSType>
where
    JSType: GetConstructorTarget,
    Ptr<Isolate>: ConstructRustWrappingType<T, JSType>,
{
    let ctor = <JSType as GetConstructorTarget>::get_constructor_target(isolate);
    <Ptr<Isolate> as ConstructRustWrappingType<T, JSType>>::construct_rust_wrapping_type(
        isolate,
        ctor,
        <DirectHandle<HeapObject>>::from_direct_handle_js_function(ctor),
        rust_value,
    )
}

pub unsafe fn construct_rust_wrapping_type_result<JSType: Copy, T: Copy>(
    isolate: Ptr<Isolate>,
    rust_result: Ptr<result<unique_ptr<T, default_delete<T>>, TemporalError>>,
) -> MaybeDirectHandle<JSType>
where
    optional::optional<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    JSType: GetConstructorTarget,
    T: OperatorDelete,
    Ptr<Isolate>: ConstructRustWrappingType<T, JSType>,
{
    let ctor = <JSType as GetConstructorTarget>::get_constructor_target(isolate);
    construct_rust_wrapping_type_js_function_result(
        isolate,
        ctor,
        DirectHandle::from_direct_handle_js_function(ctor),
        rust_result,
    )
}

// ====== Numeric conversions ======

/// Note: All of these IntegralDouble functions MUST
/// be given an integral number, typically obtained via
/// to_integer_if_integral or to_integer_with_truncation.
// DCHECK((base::is_value_in_range_for_numeric_type<IntegerType, double>(d)));
// DCHECK_EQ(nearbyint(d), d);
pub unsafe fn cast_integral_double_i32(d: f64) -> i32 { rt::f64_to_i32(d) }

// DCHECK((base::is_value_in_range_for_numeric_type<IntegerType, double>(d)));
// DCHECK_EQ(nearbyint(d), d);
pub unsafe fn cast_integral_double_i8(d: f64) -> i8 { rt::f64_to_i8(d) }

// DCHECK((base::is_value_in_range_for_numeric_type<IntegerType, double>(d)));
// DCHECK_EQ(nearbyint(d), d);
pub unsafe fn cast_integral_double_u8(d: f64) -> u8 { rt::f64_to_u8(d) }

// DCHECK((base::is_value_in_range_for_numeric_type<IntegerType, double>(d)));
// DCHECK_EQ(nearbyint(d), d);
pub unsafe fn cast_integral_double_u16(d: f64) -> u16 { rt::f64_to_u16(d) }

rt::forward!(f64 as CastIntegralDouble<i32>: cast_integral_double(d: Self) -> i32 = cast_integral_double_i32);
rt::forward!(f64 as CastIntegralDouble<u8>: cast_integral_double(d: Self) -> u8 = cast_integral_double_u8);

pub unsafe fn clamp_integral_double_i32(d: f64, min: i32, max: i32) -> i32 {
    // DCHECK_EQ(nearbyint(d), d);
    let clamped = *clamp(d.p(), Ptr::to(&mut (min as f64)), Ptr::to(&mut (max as f64)));
    cast_integral_double_i32(clamped)
}

pub unsafe fn clamp_integral_double_i8(d: f64, min: i8, max: i8) -> i8 {
    // DCHECK_EQ(nearbyint(d), d);
    let clamped = *clamp(d.p(), Ptr::to(&mut (min as f64)), Ptr::to(&mut (max as f64)));
    cast_integral_double_i8(clamped)
}

pub unsafe fn clamp_integral_double_u8(d: f64, min: u8, max: u8) -> u8 {
    // DCHECK_EQ(nearbyint(d), d);
    let clamped = *clamp(d.p(), Ptr::to(&mut (min as f64)), Ptr::to(&mut (max as f64)));
    cast_integral_double_u8(clamped)
}

pub unsafe fn clamp_integral_double_u16(d: f64, min: u16, max: u16) -> u16 {
    // DCHECK_EQ(nearbyint(d), d);
    let clamped = *clamp(d.p(), Ptr::to(&mut (min as f64)), Ptr::to(&mut (max as f64)));
    cast_integral_double_u16(clamped)
}

pub unsafe fn clamp_integral_double_to_range_i32(d: f64) -> i32 { clamp_integral_double_i32(d, i32::MIN, i32::MAX) }

pub unsafe fn clamp_integral_double_to_range_i8(d: f64) -> i8 { clamp_integral_double_i8(d, i8::MIN, i8::MAX) }

pub trait New_2: Sized {
    unsafe fn new(p1: NullMaybeType) -> Self;
}

pub trait CastIntegralDouble<IntegerType>: Sized {
    unsafe fn cast_integral_double(d: f64) -> IntegerType;
}

pub unsafe fn check_double_in_range<IntegerType: Copy, T: Copy>(isolate: Ptr<Isolate>, d: f64) -> Maybe<IntegerType>
where
    T: Check<f64>,
    Maybe<IntegerType>: New_2,
    f64: CastIntegralDouble<IntegerType>,
{
    if !is_value_in_range_for_numeric_type::<_, { IS_SUPPORTED }, IsValueInRangeFastOp<IntegerType, f64>, _, T>(d) {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<22>(INTEGER_OUT_OF_RANGE.p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return <Maybe<IntegerType> as New_2>::new(NULL_MAYBE);
    }
    just(<f64 as CastIntegralDouble<IntegerType>>::cast_integral_double(d))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tointegerifintegral
pub unsafe fn to_integer_if_integral(
    isolate: Ptr<Isolate>,
    argument: DirectHandle<Object, Handle<Object>>,
) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle::<Number, Handle<Number>>::new();
    if !Object::to_number_object_direct_handle(isolate, argument).to_direct_handle_ptr(number.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    let number_double = Object::number_value(number.deref());
    // 2. If number is not an integral Number, throw a RangeError exception.
    if !isfinite_f64(number_double) || rt::math::nearbyint(number_double) != number_double {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<25>(FINITE_INTEGER.p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 3. Return ℝ(number).
    just_copy(number_double)
}

/// temporal_rs currently accepts integer types in cases where
/// the spec uses a double (and bounds-checks later). This helper
/// allows safely converting objects to some known integer type.
///
/// TODO(manishearth) This helper should be removed when it is unnecessary.
/// Tracked in https://github.com/boa-dev/temporal/issues/334
pub unsafe fn to_integer_type_if_integral(
    isolate: Ptr<Isolate>,
    argument: DirectHandle<Object, Handle<Object>>,
) -> Maybe<isize> {
    let mut d = 0.0f64;
    if !to_integer_if_integral(isolate, argument).to(d.p()) {
        // DCHECK((isolate)->has_exception());
        return Maybe::<isize>::from_null_maybe_type_isize(NULL_MAYBE);
    }
    if !is_value_in_range_for_numeric_type::<
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<isize, f64>,
        _,
        DstRangeRelationToSrcRangeImpl<isize, f64>,
    >(d)
    {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<22>(INTEGER_OUT_OF_RANGE.p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<isize>::from_null_maybe_type_isize(NULL_MAYBE);
    }
    just::<isize>(rt::f64_to_isize(d))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tointegerwithtruncation
pub unsafe fn to_integer_with_truncation(
    isolate: Ptr<Isolate>,
    argument: DirectHandle<Object, Handle<Object>>,
) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle::<Number, Handle<Number>>::new();
    if !Object::to_number_object_direct_handle(isolate, argument).to_direct_handle_ptr(number.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    let number_double = Object::number_value(number.deref());
    // 2. If number is NaN, +∞𝔽 or -∞𝔽, throw a RangeError exception.
    if !isfinite_f64(number_double) {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<25>(FINITE_INTEGER.p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 3. Return truncate(number).
    just::<f64>(rt::math::trunc(number_double))
}

pub unsafe fn to_integer_with_truncation_plain(p0: *mut Isolate, p1: usize) -> Maybe<f64> {
    to_integer_with_truncation(Ptr::new(p0), rt::same_bytes(p1))
}

/// Same as to_integer_with_truncation, but returns 0 when undefined
pub unsafe fn to_integer_with_truncation_or_zero(
    isolate: Ptr<Isolate>,
    argument: DirectHandle<Object, Handle<Object>>,
) -> Maybe<f64> {
    if is_undefined_object(argument.deref_object()) {
        return just(0.0);
    }
    to_integer_with_truncation(isolate, argument)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-topositiveintegerwithtruncation
pub unsafe fn to_positive_integer_with_truncation(
    isolate: Ptr<Isolate>,
    argument: DirectHandle<Object, Handle<Object>>,
) -> Maybe<f64> {
    // 1. Let integer be ?ToIntegerWithTruncation(argument).
    let mut integer = 0.0f64;
    if !to_integer_with_truncation(isolate, argument).to(integer.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 2. If integer is ≤ 0, throw a RangeError exception
    if integer <= 0.0 {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<27>(
                            Ptr::new(rt::literal(b"Expected positive integer.\0")),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 3. Return integer.
    just_copy(integer)
}

pub unsafe fn to_positive_integer_with_truncation_plain(p0: *mut Isolate, p1: usize) -> Maybe<f64> {
    to_positive_integer_with_truncation(Ptr::new(p0), rt::same_bytes(p1))
}

pub const U64_HIGH_BIT_MASK: usize = 1 << 63;

/// Throws RangeErrors for out-of-range BigInts, checking IsValidEpochNanoseconds
pub unsafe fn get_i128_from_bigint(isolate: Ptr<Isolate>, bigint: DirectHandle<BigInt>) -> Maybe<I128Nanoseconds> {
    if bigint.words64_count() > 2 {
        // 3. ! IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // range_error exception.
        //
        // This only performs part of the check, the rest of it is done below with
        // is_valid()
        throw_new_error_2!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<26>(NS_OUT_OF_RANGE.p(), AllocationType::Young)
            )
        );
    }
    let mut words: [usize; 2] = [0, 0];
    let mut word_count: u32 = 2;
    let mut sign_bit: i32 = 0;
    bigint.to_words_array64(sign_bit.p(), word_count.p(), words.p().cast());
    if (words[1] & U64_HIGH_BIT_MASK) != 0 {
        throw_new_error_2!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<26>(NS_OUT_OF_RANGE.p(), AllocationType::Young)
            )
        );
    }
    let mut high = words[1];
    if sign_bit == 1 {
        high |= U64_HIGH_BIT_MASK;
    }
    let mut ns = rt::room!(I128Nanoseconds);
    ns.high = high;
    ns.low = words[0];
    if !ns.is_valid() {
        throw_new_error_2!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<26>(NS_OUT_OF_RANGE.p(), AllocationType::Young)
            )
        );
    }
    just_copy(ns)
}

pub static NS_OUT_OF_RANGE: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"Nanoseconds out of range."));

pub unsafe fn i128_to_bigint(isolate: Ptr<Isolate>, ns: I128Nanoseconds) -> MaybeDirectHandle<BigInt> {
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
    BigInt::from_words64(isolate, sign_bit as i32, 2, words.p().cast())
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
        _,
        { IS_SUPPORTED },
        IsValueInRangeFastOp<i32, f64>,
        _,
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

pub unsafe fn to_month_code_plain(p0: *mut Maybe<string>, p1: *mut Isolate, p2: usize) {
    to_month_code(Ptr::new(p0), Ptr::new(p1), rt::same_bytes(p2))
}

// ====== Options getters ======

/// https://tc39.es/proposal-temporal/#sec-temporal-tomonthcode
pub unsafe fn to_month_code(
    ret: Ptr<Maybe<string>>,
    isolate: Ptr<Isolate>,
    argument: DirectHandle<Object, Handle<Object>>,
) {
    // 1. Let monthCode be ?ToPrimitive(argument, string).
    let mut mc_prim = DirectHandle::<Object, Handle<Object>>::new();
    if is_js_receiver(argument.deref_object()) {
        if !JSReceiver::to_primitive_direct_handle(
            isolate,
            cast::<JSReceiver, Object, _, _>(argument),
            ToPrimitiveHint::String,
        )
        .to_direct_handle_ptr(mc_prim.p())
        {
            rt::dcheck!(isolate.has_exception());
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
    } else {
        mc_prim = argument;
    }
    // 2. If monthCode is not a String, throw a TypeError exception.
    if !is_string(mc_prim.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate
                    .factory()
                    .new_string_from_static_chars::<25>(MONTH_CODE_OUT_OF_RANGE.p(), AllocationType::Young)
            ),
            ret
        );
    }
    rt::object!(string, month_code = cast::<String, Object, _, Tagged<String>>(mc_prim.deref_object()).to_std_string());
    // 3. If the length of monthCode is not 3 or 4, throw a RangeError exception.
    if month_code.size() != 3 && month_code.size() != 4 {
        throw_new_error!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate
                    .factory()
                    .new_string_from_static_chars::<25>(MONTH_CODE_OUT_OF_RANGE.p(), AllocationType::Young)
            ),
            ret
        );
    }
    // 4. If the first code unit of monthCode is not 0x004D (LATIN CAPITAL LETTER
    // M), throw a range_error exception.
    if *month_code.index_mut(0) as u8 != b'M' {
        throw_new_error!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate
                    .factory()
                    .new_string_from_static_chars::<25>(MONTH_CODE_OUT_OF_RANGE.p(), AllocationType::Young)
            ),
            ret
        );
    }
    // 5. If the second code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a range_error
    // exception.
    if *month_code.index_mut(1) < b'0' as i8 || *month_code.index_mut(1) > b'9' as i8 {
        throw_new_error!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate
                    .factory()
                    .new_string_from_static_chars::<25>(MONTH_CODE_OUT_OF_RANGE.p(), AllocationType::Young)
            ),
            ret
        );
    }
    // 6. If the third code unit of monthCode is not in the inclusive interval
    // from 0x0030 (DIGIT ZERO) to 0x0039 (DIGIT NINE), throw a range_error
    // exception.
    if *month_code.index_mut(2) < b'0' as i8 || *month_code.index_mut(2) > b'9' as i8 {
        throw_new_error!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate
                    .factory()
                    .new_string_from_static_chars::<25>(MONTH_CODE_OUT_OF_RANGE.p(), AllocationType::Young)
            ),
            ret
        );
    }
    // 7. If the length of monthCode is 4 and the fourth code unit of monthCode is
    // not 0x004C (LATIN CAPITAL LETTER L), throw a range_error exception.
    if month_code.size() == 4 && *month_code.index_mut(3) as u8 != b'L' {
        throw_new_error!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate
                    .factory()
                    .new_string_from_static_chars::<25>(MONTH_CODE_OUT_OF_RANGE.p(), AllocationType::Young)
            ),
            ret
        );
    }
    // 8. Let monthCodeDigits be the substring of monthCode from 1 to 3.
    // 9. Let monthCodeInteger be ℝ(StringToNumber(monthCodeDigits)).
    // 10. If monthCodeInteger is 0 and the length of monthCode is not 4, throw a
    // range_error exception.
    if *month_code.index_mut(1) as u8 == b'0' && *month_code.index_mut(2) as u8 == b'0' && month_code.size() != 4 {
        throw_new_error!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate
                    .factory()
                    .new_string_from_static_chars::<25>(MONTH_CODE_OUT_OF_RANGE.p(), AllocationType::Young)
            ),
            ret
        );
    }
    // 11. Return monthCode.
    just_copy_3(ret, month_code);
}

pub static MONTH_CODE_OUT_OF_RANGE: rt::Const<[i8; 25]> = rt::Const::new(rt::chars(b"Month code out of range."));

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaloverflow
/// Also handles the undefined check from get_options_object
pub unsafe fn to_temporal_overflow_handle_undefined(
    isolate: Ptr<Isolate>,
    maybe_options: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> Maybe<ArithmeticOverflow> {
    let mut options = DirectHandle::<Object, Handle<Object>>::new();
    // Default is "constrain"
    if !maybe_options.to_handle_direct_handle_ptr(options.p()) || is_undefined_object(options.deref_object()) {
        return just(ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN));
    }
    let overflow_ident = isolate.factory().overflow_string();
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        throw_new_error_2!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::TemporalWithArg,
                isolate.factory().new_string_from_static_chars::<23>(OPTION_MUST_BE_OBJECT.p(), AllocationType::Young),
                overflow_ident
            )
        );
    }
    // 2. Return ? GetOption(options, "overflow", « String », « "constrain",
    // "reject" », "constrain").
    get_string_option_string_view_2::<ArithmeticOverflow>(
        isolate,
        cast::<JSReceiver, Object, _, _>(options),
        DirectHandle::from_handle_internalized_string(overflow_ident),
        method_name,
        span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
            string_view::of(c"constrain"),
            string_view::of(c"reject"),
        ])))),
        span::from_array(Ptr::to(&mut to_array_2::<ArithmeticOverflow>(Ptr::to(&mut [
            ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN),
            ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::REJECT),
        ])))),
        optional_3::<ArithmeticOverflow>::from_value_5(ArithmeticOverflow::CONSTRAIN),
    )
}

// https://tc39.es/proposal-temporal/#sec-temporal-getdirectionoption

pub unsafe fn get_direction_option(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
) -> Maybe<TransitionDirection> {
    // 1. Let stringValue be ? GetOption(options, "direction", string, « "next",
    // "previous" », required).
    let mut dir = TransitionDirection::new();
    if !get_string_option_string_view_2::<TransitionDirection>(
        isolate,
        cast::<JSReceiver, JSReceiver, _, _>(options),
        DirectHandle::from_handle_internalized_string(isolate.factory().direction_string()),
        method_name,
        span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
            string_view::of(c"next"),
            string_view::of(c"previous"),
        ])))),
        span::from_array(Ptr::to(&mut to_array_2::<TransitionDirection>(Ptr::to(&mut [
            TransitionDirection::from_transition_direction_value(TransitionDirection::NEXT),
            TransitionDirection::from_transition_direction_value(TransitionDirection::PREVIOUS),
        ])))),
        optional_3::<TransitionDirection>::from_nullopt_t(NULLOPT),
    )
    .to(dir.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    just_copy(dir)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaldisambiguationoption
/// Also handles the undefined check from get_options_object
pub unsafe fn get_temporal_disambiguation_option_handle_undefined(
    isolate: Ptr<Isolate>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> Maybe<Disambiguation> {
    // Default is "compatible"
    if is_undefined_object(options.deref_object()) {
        return just(Disambiguation::from_disambiguation_value(Disambiguation::COMPATIBLE));
    }
    let disambiguation_ident = isolate.factory().disambiguation_string();
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        throw_new_error_2!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::TemporalWithArg,
                isolate.factory().new_string_from_static_chars::<23>(OPTION_MUST_BE_OBJECT.p(), AllocationType::Young),
                disambiguation_ident
            )
        );
    }
    // 1. Let stringValue be ?GetOption(options, "disambiguation", string, «
    // "compatible", "earlier", "later", "reject" », "compatible").
    get_string_option_string_view_2::<Disambiguation>(
        isolate,
        cast::<JSReceiver, Object, _, _>(options),
        DirectHandle::from_handle_internalized_string(disambiguation_ident),
        method_name,
        span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
            string_view::of(c"compatible"),
            string_view::of(c"earlier"),
            string_view::of(c"later"),
            string_view::of(c"reject"),
        ])))),
        span::from_array(Ptr::to(&mut to_array_4::<Disambiguation>(Ptr::to(&mut [
            Disambiguation::from_disambiguation_value(Disambiguation::COMPATIBLE),
            Disambiguation::from_disambiguation_value(Disambiguation::EARLIER),
            Disambiguation::from_disambiguation_value(Disambiguation::LATER),
            Disambiguation::from_disambiguation_value(Disambiguation::REJECT),
        ])))),
        optional_3::<Disambiguation>::from_value_5(Disambiguation::COMPATIBLE),
    )
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporaloffsetoption
/// Also handles the undefined check from get_options_object
pub unsafe fn get_temporal_offset_option_handle_undefined(
    isolate: Ptr<Isolate>,
    options: DirectHandle<Object, Handle<Object>>,
    fallback: OffsetDisambiguation,
    method_name: Ptr<i8>,
) -> Maybe<OffsetDisambiguation> {
    // Default is fallback
    if is_undefined_object(options.deref_object()) {
        return just_copy(fallback);
    }
    let offset_ident = isolate.factory().offset_string();
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        throw_new_error_2!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::TemporalWithArg,
                isolate.factory().new_string_from_static_chars::<23>(OPTION_MUST_BE_OBJECT.p(), AllocationType::Young),
                offset_ident
            )
        );
    }
    // 5. Let stringValue be ? GetOption(options, "offset", string, « "prefer",
    // "use", "ignore", "reject" », stringFallback).
    get_string_option_string_view_2::<OffsetDisambiguation>(
        isolate,
        cast::<JSReceiver, Object, _, _>(options),
        DirectHandle::from_handle_internalized_string(offset_ident),
        method_name,
        span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
            string_view::of(c"prefer"),
            string_view::of(c"use"),
            string_view::of(c"ignore"),
            string_view::of(c"reject"),
        ])))),
        span::from_array(Ptr::to(&mut to_array_4::<OffsetDisambiguation>(Ptr::to(&mut [
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::PREFER),
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::USE),
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::IGNORE),
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::REJECT),
        ])))),
        optional_3::from_value_2(fallback),
    )
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalfractionalseconddigitsoption
pub unsafe fn get_temporal_fractional_second_digits_option(
    isolate: Ptr<Isolate>,
    normalized_options: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
) -> Maybe<Precision> {
    let auto_val = Precision { is_minute: false, precision: optional_2::from_nullopt_t(NULLOPT) };
    let factory = isolate.factory();
    // 1. Let digitsValue be ?Get(options, "fractionalSecondDigits").
    let mut digits_val = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property(
        isolate,
        normalized_options,
        DirectHandle::from_handle_internalized_string(factory.fractional_second_digits_string()),
    )
    .to_direct_handle(digits_val.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If digitsValue is undefined, return auto.
    if is_undefined_object(digits_val.deref_object()) {
        return just_copy(auto_val);
    }
    // 3. If digitsValue is not a Number, then
    if !is_number(digits_val.deref_object()) {
        let mut string = <DirectHandle<String>>::new();
        if !Object::to_string_object_direct_handle(isolate, digits_val).to(string.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        //  a. If ? ToString(digitsValue) is not "auto", throw a RangeError
        //  exception.
        if !String::equals_isolate(
            isolate,
            string,
            DirectHandle::from_handle_internalized_string(factory.auto_string()),
        ) {
            throw_new_error_3!(
                isolate,
                new_range_error_with_args_internalized_string(
                    MessageTemplate::PropertyValueOutOfRange,
                    factory.fractional_second_digits_string()
                )
            );
        }
        //  b. Return auto.
        return just_copy(auto_val);
    }
    // 4. If digitsValue is NaN, +∞𝔽, or -∞𝔽, throw a RangeError exception.
    let digits_num = cast::<Number, Object, _, TaggedUnion<Number, TaggedObject>>(digits_val.deref_object());
    let digits_float = Object::number_value(digits_num);
    if isnan_f64(digits_float) || isinf_f64(digits_float) {
        throw_new_error_3!(
            isolate,
            new_range_error_with_args_internalized_string(
                MessageTemplate::PropertyValueOutOfRange,
                factory.fractional_second_digits_string()
            )
        );
    }
    // 5. Let digitCount be floor(ℝ(digitsValue)).
    let digit_count: f64 = rt::math::floor(digits_float);
    // 6. If digitCount < 0 or digitCount > 9, throw a RangeError exception.
    if digit_count < 0.0 || digit_count > 9.0 {
        throw_new_error_3!(
            isolate,
            new_range_error_with_args_internalized_string(
                MessageTemplate::PropertyValueOutOfRange,
                factory.fractional_second_digits_string()
            )
        );
    }
    let clamped = cast_integral_double_u8(digit_count);
    just(Precision { is_minute: false, precision: optional_2::from_value_2(clamped) })
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalunitvaluedoption
pub unsafe fn get_temporal_unit_valued_option(
    isolate: Ptr<Isolate>,
    normalized_options: DirectHandle<JSReceiver>,
    key: DirectHandle<String>,
    default_value: DefaultValue,
    method_name: Ptr<i8>,
) -> Maybe<optional_3<Unit>> {
    // 1. Let allowedStrings be a List containing all values in the "Singular
    // property name" and "Plural property name" columns of Table 21, except the
    // header row.
    // 2. Append "auto" to allowedStrings.
    // 3. NOTE: For each singular Temporal unit name that is contained within
    // allowedStrings, the corresponding plural name is also contained within it.

    // 4. If default is unset, then
    // a. Let defaultValue be undefined.

    let mut wrapped_default = optional_3::<optional_3<Unit>>::from_nullopt_t(NULLOPT);
    if matches!(default_value, DefaultValue::Unset) {
        // get_string_option treats a null default as REQUIRED
        // however, we also wish to handle undefined/UNSET here, which we
        // represent as a None value in the inner optional
        wrapped_default = make_optional::<_, optional_3<optional_3<Unit>>>(optional_3::<Unit>::from_nullopt_t(NULLOPT));
    }
    // 6. Let value be ? GetOption(options, key, string, allowedStrings,
    // defaultValue).

    let mut value = optional_2::<u32>::new();
    if !get_string_option_string_view_2::<optional_2<u32>>(
        isolate,
        normalized_options,
        key,
        method_name,
        span::from_array::<21>(GET_TEMPORAL_UNIT_VALUED_OPTION_STRS.p()),
        span::<optional_2<u32>>::from_array::<21>(GET_TEMPORAL_UNIT_VALUED_OPTION_ENUMS.p()),
        optional_3::<optional_2<u32>>::from_unit(wrapped_default.p()),
    )
    .to_unit_value(value.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 7. If value is undefined, return unset.
    // 8. If value is "auto", return auto.
    // 9. Return the value in the "Value" column of Table 21 corresponding to the
    // row with value in its "Singular property name" or "Plural property name"
    // column.
    if value.has_value() {
        just(optional_3::from_value(Unit::new(*value.value_mut())))
    } else {
        just(optional_3::<Unit>::from_nullopt_t(NULLOPT))
    }
}

// 1. Let allowedStrings be a List containing all values in the "Singular
// property name" and "Plural property name" columns of Table 21, except the
// header row.
// 2. Append "auto" to allowedStrings.
// 3. NOTE: For each singular Temporal unit name that is contained within
// allowedStrings, the corresponding plural name is also contained within it.

pub static GET_TEMPORAL_UNIT_VALUED_OPTION_STRS: rt::Const<array<string_view, 21>> =
    rt::Const::new(array::<string_view, 21> {
        __elems: [
            string_view::of(c"year"),
            string_view::of(c"month"),
            string_view::of(c"week"),
            string_view::of(c"day"),
            string_view::of(c"hour"),
            string_view::of(c"minute"),
            string_view::of(c"second"),
            string_view::of(c"millisecond"),
            string_view::of(c"microsecond"),
            string_view::of(c"nanosecond"),
            string_view::of(c"auto"),
            string_view::of(c"years"),
            string_view::of(c"months"),
            string_view::of(c"weeks"),
            string_view::of(c"days"),
            string_view::of(c"hours"),
            string_view::of(c"minutes"),
            string_view::of(c"seconds"),
            string_view::of(c"milliseconds"),
            string_view::of(c"microseconds"),
            string_view::of(c"nanoseconds"),
        ],
    });

pub static GET_TEMPORAL_UNIT_VALUED_OPTION_ENUMS: rt::Const<array<optional_2<u32>, 21>> =
    rt::Const::new(array::<optional_2<u32>, 21> {
        __elems: [
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::YEAR, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MONTH, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::WEEK, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::DAY, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::HOUR, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MINUTE, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::SECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MILLISECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MICROSECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::NANOSECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::AUTO, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::YEAR, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MONTH, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::WEEK, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::DAY, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::HOUR, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MINUTE, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::SECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MILLISECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::MICROSECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
            optional_2::<u32> {
                base: __optional_move_assign_base::<u32> {
                    base: __optional_copy_assign_base::<u32> {
                        base: OptionalMoveBaseTrue::<u32, __optional_copy_base<u32>> {
                            base: __optional_copy_base::<u32> {
                                base: __optional_storage_base::<u32, OptionalDestructBaseTrue<u32>> {
                                    base: OptionalDestructBaseTrue::<u32> { __val: Unit::NANOSECOND, __engaged: true },
                                    _of: PhantomData,
                                },
                            },
                            _of: PhantomData,
                        },
                    },
                },
            },
        ],
    });

pub unsafe fn validate_temporal_unit_value(
    isolate: Ptr<Isolate>,
    value_or_unset: optional_3<Unit>,
    unit_group: UnitGroup,
    extra_values: optional_3<Unit>,
) -> MaybeVoid {
    // 1. If value is unset, return unused.
    if !value_or_unset.base.has_value() {
        return just_void();
    }
    let value = *value_or_unset.value_mut();
    // 2. If extraValues is present and extraValues contains value, return unused.
    if eq_value_unit(extra_values.p(), value.p()) {
        return just_void();
    }
    // 3. Let category be the value in the “Category” column of the row of Table
    // 21 whose “Value” column contains value. If there is no such row, throw a
    // range_error exception.
    // 4. If category is date and unitGroup is date or datetime, return unused.
    // 5. If category is time and unitGroup is time or datetime, return unused.
    match value.to_unit_value() {
        Unit::AUTO => {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_range_error_with_args_string_handle(
                            MessageTemplate::Temporal,
                            isolate.factory().new_string_from_static_chars::<27>(
                                Ptr::new(rt::literal(b"Auto unit not allowed here\0")),
                                AllocationType::Young,
                            ),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeVoid::from_null_maybe_type(NULL_MAYBE);
        }
        Unit::YEAR | Unit::MONTH | Unit::WEEK | Unit::DAY => {
            if matches!(unit_group, UnitGroup::Date | UnitGroup::DateTime) {
                return just_void();
            } else {
                isolate.throw(
                    TaggedObject::from_tagged_impl(
                        isolate
                            .factory()
                            .new_range_error_with_args_string_handle(
                                MessageTemplate::Temporal,
                                isolate.factory().new_string_from_static_chars::<34>(
                                    Ptr::new(rt::literal(b"Found date unit, expect time unit\0")),
                                    AllocationType::Young,
                                ),
                            )
                            .deref()
                            .base
                            .base,
                    ),
                    Ptr::null(),
                    false,
                );
                return MaybeVoid::from_null_maybe_type(NULL_MAYBE);
            }
        }
        _ => {
            if matches!(unit_group, UnitGroup::Time | UnitGroup::DateTime) {
                return just_void();
            }
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_range_error_with_args_string_handle(
                            MessageTemplate::Temporal,
                            isolate.factory().new_string_from_static_chars::<34>(
                                Ptr::new(rt::literal(b"Found date unit, expect time unit\0")),
                                AllocationType::Young,
                            ),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return MaybeVoid::from_null_maybe_type(NULL_MAYBE);
        }
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-canonicalizecalendar
pub unsafe fn canonicalize_calendar(isolate: Ptr<Isolate>, calendar: DirectHandle<String>) -> Maybe<AnyCalendarKind> {
    rt::object!(string, s = calendar.to_std_string());
    // 2. If calendars does not contain the ASCII-lowercase of id, throw a
    // range_error exception.
    transform(s.begin_mut(), s.end_mut(), s.begin_mut(), Some(tolower));
    let cal = AnyCalendarKind::get_for_str(s.to_basic_string_view());
    if !cal.base.has_value() {
        throw_new_error_2!(
            isolate,
            new_range_error_with_2_args_string_direct_handle_string(
                MessageTemplate::TemporalWithArg,
                isolate.factory().new_string_from_static_chars::<22>(
                    Ptr::new(rt::literal(b"Unknown calendar type\0")),
                    AllocationType::Young
                ),
                calendar
            )
        );
    }
    // Other steps unnecessary, we're not storing these as -u- values but rather
    // as enums.
    just_copy(*cal.value_mut())
}

/// https://tc39.es/proposal-temporal/#sec-temporal-getroundingincrementoption
pub unsafe fn get_rounding_increment_option(
    isolate: Ptr<Isolate>,
    normalized_options: DirectHandle<JSReceiver>,
) -> Maybe<u32> {
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    // 1. Let value be ? Get(options, "roundingIncrement").
    if !JSReceiver::get_property(
        isolate,
        normalized_options,
        DirectHandle::from_handle_internalized_string(isolate.factory().rounding_increment_string()),
    )
    .to_direct_handle(value.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<u32>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 2. If value is undefined, return 1𝔽.
    if is_undefined_object(value.deref_object()) {
        return just(1);
    }
    // 3. Let integerIncrement be ? ToIntegerWithTruncation(value).
    let mut integer_increment = 0.0f64;
    if !to_integer_with_truncation(isolate, value).to(integer_increment.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<u32>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 4. If integerIncrement < 1 or integerIncrement > 10**9, throw a RangeError
    // exception.
    if integer_increment < 1.0 || integer_increment > 1e9 {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_range_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<22>(INTEGER_OUT_OF_RANGE.p(), AllocationType::Young),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        return Maybe::<u32>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    just::<u32>(rt::f64_to_u32(integer_increment))
}

/// sec-temporal-getroundingmodeoption
pub unsafe fn get_rounding_mode_option(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    fallback: RoundingMode,
    method_name: Ptr<i8>,
) -> Maybe<RoundingMode> {
    // 1. Return ? GetOption(normalizedOptions, "roundingMode", "string", «
    // "ceil", "floor", "expand", "trunc", "halfCeil", "halfFloor", "halfExpand",
    // "halfTrunc", "halfEven" », fallback).

    get_string_option_string_view_2::<RoundingMode>(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().rounding_mode_string()),
        method_name,
        span::from_array(Ptr::to(&mut to_array(Ptr::to(&mut [
            string_view::of(c"ceil"),
            string_view::of(c"floor"),
            string_view::of(c"expand"),
            string_view::of(c"trunc"),
            string_view::of(c"halfCeil"),
            string_view::of(c"halfFloor"),
            string_view::of(c"halfExpand"),
            string_view::of(c"halfTrunc"),
            string_view::of(c"halfEven"),
        ])))),
        span::<RoundingMode>::from_array::<9>(GET_ROUNDING_MODE_OPTION_VALUES.p()),
        optional_3::from_value_2(fallback),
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
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
) -> Maybe<DisplayOffset> {
    // 1. Let stringValue be ?GetOption(options, "offset", string, « "auto",
    // "never" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. Return auto.
    get_string_option_string_view_2::<DisplayOffset>(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().offset_string()),
        method_name,
        span::from_array(Ptr::to(&mut to_array_2::<string_view>(Ptr::to(&mut [
            string_view::of(c"auto"),
            string_view::of(c"never"),
        ])))),
        span::<DisplayOffset>::from_array::<2>(GET_TEMPORAL_SHOW_OFFSET_OPTION_VALUES.p()),
        optional_3::<DisplayOffset>::from_value_5(DisplayOffset::AUTO),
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
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
) -> Maybe<DisplayTimeZone> {
    // 1. Let stringValue be ? GetOption(options, "timeZoneName", string, «
    // "auto", "never", "critical" », "auto").
    // 2. If stringValue is "never", return never.
    // 3. If stringValue is "critical", return critical.
    get_string_option_string_view_2::<DisplayTimeZone>(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().time_zone_name_string()),
        method_name,
        span::from_array(Ptr::to(&mut to_array_3::<string_view>(Ptr::to(&mut [
            string_view::of(c"auto"),
            string_view::of(c"never"),
            string_view::of(c"critical"),
        ])))),
        span::<DisplayTimeZone>::from_array::<3>(GET_TEMPORAL_SHOW_TIME_ZONE_NAME_OPTION_VALUES.p()),
        optional_3::<DisplayTimeZone>::from_value_5(DisplayTimeZone::AUTO),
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
    isolate: Ptr<Isolate>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    unit_group: UnitGroup,
    fallback_smallest_unit: optional_3<Unit>,
    method_name: Ptr<i8>,
) -> Maybe<DifferenceSettings> {
    let mut options = <DirectHandle<JSReceiver>>::new();
    // 1. Set options to ? GetOptionsObject(options).
    if !get_options_object(isolate, options_obj, method_name).to(options.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. Let largestUnit be ? GetTemporalUnitValuedOption(options, "largestUnit",
    // unset).
    let mut largest_unit = optional_3::<Unit>::new();
    if !get_temporal_unit_valued_option(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().largest_unit_string()),
        DefaultValue::Unset,
        method_name,
    )
    .to_unit(largest_unit.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 4. Let roundingIncrement be ?GetRoundingIncrementOption(options).
    let mut rounding_increment: u32 = 0;
    if !get_rounding_increment_option(isolate, options).to(rounding_increment.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 5. Let roundingMode be ?GetRoundingModeOption(options, trunc).
    let mut rounding_mode = RoundingMode::new();
    if !get_rounding_mode_option(
        isolate,
        options,
        RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
        method_name,
    )
    .to(rounding_mode.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(options,
    // "smallestUnit", unset).
    let mut smallest_unit = optional_3::<Unit>::new();
    if !get_temporal_unit_valued_option(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
        DefaultValue::Unset,
        method_name,
    )
    .to_unit(smallest_unit.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // remaining steps are validation, to be performed later

    just_4(Ptr::to(&mut DifferenceSettings {
        largest_unit,
        smallest_unit,
        rounding_mode: optional_3::from_value_2(rounding_mode),
        increment: optional_2::from_value_2(rounding_increment),
    }))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalshowcalendarnameoption
pub unsafe fn get_temporal_show_calendar_name_option(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
) -> Maybe<DisplayCalendar> {
    // 1. Return ? GetOption(normalizedOptions, "calendarName", « String », «
    // "auto", "always", "never" », "auto").
    get_string_option_string_view_2::<DisplayCalendar>(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().calendar_name_string()),
        method_name,
        span::from_array(Ptr::to(&mut to_array_4::<string_view>(Ptr::to(&mut [
            string_view::of(c"auto"),
            string_view::of(c"always"),
            string_view::of(c"never"),
            string_view::of(c"critical"),
        ])))),
        span::from_array(Ptr::to(&mut to_array_4::<DisplayCalendar>(Ptr::to(&mut [
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::AUTO),
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::ALWAYS),
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::NEVER),
            DisplayCalendar::from_display_calendar_value(DisplayCalendar::CRITICAL),
        ])))),
        optional_3::<DisplayCalendar>::from_value_5(DisplayCalendar::AUTO),
    )
}

/// convenience method for getting the "calendar" field off of a Temporal object
pub unsafe fn extract_calendar_from(
    isolate: Ptr<Isolate>,
    calendar_like: TaggedHeapObject,
) -> optional_3<AnyCalendarKind> {
    let instance_type = calendar_like.map().instance_type();
    // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // i. Return temporalCalendarLike.[[Calendar]].
    if is_js_temporal_plain_date(instance_type) {
        return optional_3::from_value(
            Ptr::to(
                &mut rt::scoped(
                    cast::<JSTemporalPlainDate, HeapObject, _, Tagged<JSTemporalPlainDate>>(calendar_like)
                        .wrapped_rust(),
                )
                .0,
            )
            .arrow_mut()
            .calendar()
            .kind(),
        );
    } else if is_js_temporal_plain_date_time(instance_type) {
        return optional_3::from_value(
            Ptr::to(
                &mut rt::scoped(
                    cast::<JSTemporalPlainDateTime, HeapObject, _, Tagged<JSTemporalPlainDateTime>>(calendar_like)
                        .wrapped_rust(),
                )
                .0,
            )
            .arrow_mut()
            .calendar()
            .kind(),
        );
    } else if is_js_temporal_plain_month_day(instance_type) {
        return optional_3::from_value(
            Ptr::to(
                &mut rt::scoped(
                    cast::<JSTemporalPlainMonthDay, HeapObject, _, Tagged<JSTemporalPlainMonthDay>>(calendar_like)
                        .wrapped_rust(),
                )
                .0,
            )
            .arrow_mut()
            .calendar()
            .kind(),
        );
    } else if is_js_temporal_plain_year_month(instance_type) {
        return optional_3::from_value(
            Ptr::to(
                &mut rt::scoped(
                    cast::<JSTemporalPlainYearMonth, HeapObject, _, Tagged<JSTemporalPlainYearMonth>>(calendar_like)
                        .wrapped_rust(),
                )
                .0,
            )
            .arrow_mut()
            .calendar()
            .kind(),
        );
    } else if is_js_temporal_zoned_date_time(instance_type) {
        return optional_3::from_value(
            Ptr::to(
                &mut rt::scoped(
                    cast::<JSTemporalZonedDateTime, HeapObject, _, Tagged<JSTemporalZonedDateTime>>(calendar_like)
                        .wrapped_rust(),
                )
                .0,
            )
            .arrow_mut()
            .calendar()
            .kind(),
        );
    }
    optional_3::from_nullopt_t(NULLOPT)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn to_temporal_calendar_identifier(
    isolate: Ptr<Isolate>,
    calendar_like: DirectHandle<Object, Handle<Object>>,
) -> Maybe<AnyCalendarKind> {
    // 1. If temporalCalendarLike is an Object, then
    if is_heap_object(calendar_like.deref_object()) {
        // a. If temporalCalendarLike has an [[InitializedTemporalDate]],
        // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
        // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
        // internal slot, then
        //
        //  i. Return temporalCalendarLike.[[Calendar]].
        let cal_field = extract_calendar_from(isolate, cast::<HeapObject, Object, _, _>(calendar_like.deref_object()));
        if cal_field.base.has_value() {
            return just_copy(*cal_field.value_mut());
        }
    }
    // 2. If temporalCalendarLike is not a String, throw a TypeError exception.
    if !is_string(calendar_like.deref_object()) {
        throw_new_error_3!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<55>(
                    Ptr::new(rt::literal(b"Calendar must be string or calendared Temporal object.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    rt::object!(string, stdstr = cast::<String, Object, _, DirectHandle<String>>(calendar_like).to_std_string());
    // 3. Let identifier be ?ParseTemporalCalendarString(temporalCalendarLike).
    // 4. Return ?CanonicalizeCalendar(identifier).
    let kind = AnyCalendarKind::parse_temporal_calendar_string(stdstr.to_basic_string_view());
    if kind.base.has_value() {
        return just_copy(*kind.value_mut());
    } else {
        throw_new_error_3!(
            isolate,
            new_range_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<24>(
                    Ptr::new(rt::literal(b"Invalid calendar string\0")),
                    AllocationType::Young
                )
            )
        );
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalcalendarslotvaluewithisodefault
pub unsafe fn get_temporal_calendar_identifier_with_iso_default(
    isolate: Ptr<Isolate>,
    options: DirectHandle<JSReceiver>,
) -> Maybe<AnyCalendarKind> {
    // 1. If item has an [[InitializedTemporalDate]],
    // [[InitializedTemporalDateTime]], [[InitializedTemporalMonthDay]],
    // [[InitializedTemporalYearMonth]], or [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    //
    // a. Return item.[[Calendar]].
    if is_heap_object_heap_object(options.deref().base) {
        let cal_field = extract_calendar_from(isolate, cast::<HeapObject, JSReceiver, _, _>(options.deref()));
        if cal_field.base.has_value() {
            return just_copy(*cal_field.value_mut());
        }
    }
    // 2. Let calendarLike be ?Get(item, "calendar").
    let mut calendar = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property(
        isolate,
        options,
        DirectHandle::from_handle_internalized_string(isolate.factory().calendar_string()),
    )
    .to_direct_handle(calendar.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 3. If calendarLike is undefined, then
    if is_undefined_object(calendar.deref_object()) {
        // a. Return "iso8601".
        return just(AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO));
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
pub unsafe fn generic_temporal_to_string_js_temporal_plain_date_display_calendar(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
    args: DisplayCalendar,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust_object = val.wrapped_rust());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let object = rust_object.raw();
    method.get::<unsafe fn(*mut string, *mut PlainDate, u32), _>(object)(
        output.p().raw(),
        method.adjust(object).raw(),
        rt::same_bytes(args),
    );
    let _output = rt::guard(output.p());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_date_display_calendar_value(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
    args: DisplayCalendarValue,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust_object = val.wrapped_rust());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let object = rust_object.raw();
    method.get::<unsafe fn(*mut string, *mut PlainDate, u32), _>(object)(
        output.p().raw(),
        method.adjust(object).raw(),
        rt::same_bytes(DisplayCalendar::from_display_calendar_value(args)),
    );
    let _output = rt::guard(output.p());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_month_day_display_calendar(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainMonthDay>,
    method: rt::MemberFn,
    args: DisplayCalendar,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainMonthDay>, rust_object = val.wrapped_rust());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let object = rust_object.raw();
    method.get::<unsafe fn(*mut string, *mut PlainMonthDay, u32), _>(object)(
        output.p().raw(),
        method.adjust(object).raw(),
        rt::same_bytes(args),
    );
    let _output = rt::guard(output.p());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_month_day_display_calendar_value(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainMonthDay>,
    method: rt::MemberFn,
    args: DisplayCalendarValue,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainMonthDay>, rust_object = val.wrapped_rust());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let object = rust_object.raw();
    method.get::<unsafe fn(*mut string, *mut PlainMonthDay, u32), _>(object)(
        output.p().raw(),
        method.adjust(object).raw(),
        rt::same_bytes(DisplayCalendar::from_display_calendar_value(args)),
    );
    let _output = rt::guard(output.p());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_year_month_display_calendar(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainYearMonth>,
    method: rt::MemberFn,
    args: DisplayCalendar,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust_object = val.wrapped_rust());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let object = rust_object.raw();
    method.get::<unsafe fn(*mut string, *mut PlainYearMonth, u32), _>(object)(
        output.p().raw(),
        method.adjust(object).raw(),
        rt::same_bytes(args),
    );
    let _output = rt::guard(output.p());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_year_month_display_calendar_value(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainYearMonth>,
    method: rt::MemberFn,
    args: DisplayCalendarValue,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust_object = val.wrapped_rust());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    let mut output = rt::room!(string);
    let object = rust_object.raw();
    method.get::<unsafe fn(*mut string, *mut PlainYearMonth, u32), _>(object)(
        output.p().raw(),
        method.adjust(object).raw(),
        rt::same_bytes(DisplayCalendar::from_display_calendar_value(args)),
    );
    let _output = rt::guard(output.p());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

/// Same as the above, but bubbles out Rust errors
pub unsafe fn generic_temporal_to_string_js_temporal_duration(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalDuration>,
    method: rt::MemberFn,
    args: ToStringRoundingOptions,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<Duration>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(*mut result<string, TemporalError, VariantString>, *mut Duration, ToStringRoundingOptions), _>(object)(t.p().raw(), method.adjust(object).raw(), args);
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_instant_nullopt_t(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalInstant>,
    method: rt::MemberFn,
    args: nullopt_t,
    args_2: ToStringRoundingOptions,
    args_3: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<Instant>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(
            *mut result<string, TemporalError, VariantString>,
            *mut Instant,
            optional_3<TimeZone>,
            ToStringRoundingOptions,
            *const Provider,
        ), _>(object)(
            t.p().raw(),
            method.adjust(object).raw(),
            optional_3::<TimeZone>::from_nullopt_t(args),
            args_2,
            args_3.to_type_ref().raw(),
        );
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_instant_time_zone(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalInstant>,
    method: rt::MemberFn,
    args: optional_3<TimeZone>,
    args_2: ToStringRoundingOptions,
    args_3: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<Instant>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(
            *mut result<string, TemporalError, VariantString>,
            *mut Instant,
            optional_3<TimeZone>,
            ToStringRoundingOptions,
            *const Provider,
        ), _>(object)(t.p().raw(), method.adjust(object).raw(), args, args_2, args_3.to_type_ref().raw());
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_date_time_display_calendar(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
    args: ToStringRoundingOptions,
    args_2: DisplayCalendar,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(
            *mut result<string, TemporalError, VariantString>,
            *mut PlainDateTime,
            ToStringRoundingOptions,
            u32,
        ), _>(object)(t.p().raw(), method.adjust(object).raw(), args, rt::same_bytes(args_2));
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_date_time_display_calendar_value(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
    args: ToStringRoundingOptions,
    args_2: DisplayCalendarValue,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(
            *mut result<string, TemporalError, VariantString>,
            *mut PlainDateTime,
            ToStringRoundingOptions,
            u32,
        ), _>(object)(
            t.p().raw(),
            method.adjust(object).raw(),
            args,
            rt::same_bytes(DisplayCalendar::from_display_calendar_value(args_2)),
        );
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_plain_time(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainTime>,
    method: rt::MemberFn,
    args: ToStringRoundingOptions,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(*mut result<string, TemporalError, VariantString>, *mut PlainTime, ToStringRoundingOptions), _>(object)(t.p().raw(), method.adjust(object).raw(), args);
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_zoned_date_time_display_offset(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
    args: DisplayOffset,
    args_2: DisplayTimeZone,
    args_3: DisplayCalendar,
    args_4: ToStringRoundingOptions,
    args_5: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(
            *mut result<string, TemporalError, VariantString>,
            *mut ZonedDateTime,
            u32,
            u32,
            u32,
            ToStringRoundingOptions,
            *const Provider,
        ), _>(object)(
            t.p().raw(),
            method.adjust(object).raw(),
            rt::same_bytes(args),
            rt::same_bytes(args_2),
            rt::same_bytes(args_3),
            args_4,
            args_5.to_type_ref().raw(),
        );
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

pub unsafe fn generic_temporal_to_string_js_temporal_zoned_date_time_display_offset_value(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
    args: DisplayOffsetValue,
    args_2: DisplayTimeZoneValue,
    args_3: DisplayCalendarValue,
    args_4: ToStringRoundingOptions,
    args_5: reference_wrapper,
) -> MaybeDirectHandle<String> {
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust_object = val.wrapped_rust());
    rt::scoped!(string, output = string::new());
    // This is currently inefficient, can be improved after
    // https://github.com/rust-diplomat/diplomat/issues/866 is fixed
    if {
        let object = rust_object.raw();
        rt::temp!(t, result<string, TemporalError, VariantString>);
        method.get::<unsafe fn(
            *mut result<string, TemporalError, VariantString>,
            *mut ZonedDateTime,
            u32,
            u32,
            u32,
            ToStringRoundingOptions,
            *const Provider,
        ), _>(object)(
            t.p().raw(),
            method.adjust(object).raw(),
            rt::same_bytes(DisplayOffset::from_display_offset_value(args)),
            rt::same_bytes(DisplayTimeZone::from_display_time_zone_value(args_2)),
            rt::same_bytes(DisplayCalendar::from_display_calendar_value(args_3)),
            args_4,
            args_5.to_type_ref().raw(),
        );
        rt::object!(Maybe<string>, t_2 = extract_rust_result_string(isolate, t.live()));
        !t_2.move_to(output.p())
    } {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(output.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

// ====== Record operations ======

pub static NULL_PARTIAL_DATE: rt::Const<PartialDate> = rt::Const::new(PartialDate {
    year: optional_2::<i32> {
        base: __optional_move_assign_base::<i32> {
            base: __optional_copy_assign_base::<i32> {
                base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>> {
                    base: __optional_copy_base::<i32> {
                        base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>> {
                            base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                            _of: PhantomData,
                        },
                    },
                    _of: PhantomData,
                },
            },
        },
    },
    month: optional_2::<u8> {
        base: __optional_move_assign_base::<u8> {
            base: __optional_copy_assign_base::<u8> {
                base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                    base: __optional_copy_base::<u8> {
                        base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                            base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                            _of: PhantomData,
                        },
                    },
                    _of: PhantomData,
                },
            },
        },
    },
    month_code: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
    day: optional_2::<u8> {
        base: __optional_move_assign_base::<u8> {
            base: __optional_copy_assign_base::<u8> {
                base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                    base: __optional_copy_base::<u8> {
                        base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                            base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                            _of: PhantomData,
                        },
                    },
                    _of: PhantomData,
                },
            },
        },
    },
    era: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
    era_year: optional_2::<i32> {
        base: __optional_move_assign_base::<i32> {
            base: __optional_copy_assign_base::<i32> {
                base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>> {
                    base: __optional_copy_base::<i32> {
                        base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>> {
                            base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                            _of: PhantomData,
                        },
                    },
                    _of: PhantomData,
                },
            },
        },
    },
    calendar: AnyCalendarKind { value: AnyCalendarKind::ISO },
});

pub static NULL_PARTIAL_TIME: rt::Const<PartialTime> = rt::Const::new(rt::zeroed());

pub static NULL_PARTIAL_ZONED_DATE_TIME: rt::Const<PartialZonedDateTime> = rt::Const::new(PartialZonedDateTime {
    date: PartialDate {
        year: optional_2::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>> {
                        base: __optional_copy_base::<i32> {
                            base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>> {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        month: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        month_code: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        day: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        era: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        era_year: optional_2::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>> {
                        base: __optional_copy_base::<i32> {
                            base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>> {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        calendar: AnyCalendarKind { value: AnyCalendarKind::ISO },
    },
    time: PartialTime {
        hour: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        minute: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        second: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        millisecond: optional_2::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseTrue::<u16, __optional_copy_base<u16>> {
                        base: __optional_copy_base::<u16> {
                            base: __optional_storage_base::<u16, OptionalDestructBaseTrue<u16>> {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        microsecond: optional_2::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseTrue::<u16, __optional_copy_base<u16>> {
                        base: __optional_copy_base::<u16> {
                            base: __optional_storage_base::<u16, OptionalDestructBaseTrue<u16>> {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        nanosecond: optional_2::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseTrue::<u16, __optional_copy_base<u16>> {
                        base: __optional_copy_base::<u16> {
                            base: __optional_storage_base::<u16, OptionalDestructBaseTrue<u16>> {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
    },
    offset: optional_3::<string_view> {
        base: __optional_move_assign_base::<string_view> {
            base: __optional_copy_assign_base::<string_view> {
                base: OptionalMoveBaseTrue::<string_view, __optional_copy_base<string_view>> {
                    base: __optional_copy_base::<string_view> {
                        base: __optional_storage_base::<string_view, OptionalDestructBaseTrue<string_view>> {
                            base: OptionalDestructBaseTrue::<string_view> {
                                __val: string_view { __data: Ptr::null(), __size: 0, _of: PhantomData },
                                __engaged: false,
                            },
                            _of: PhantomData,
                        },
                    },
                    _of: PhantomData,
                },
            },
        },
    },
    timezone: optional_3::<TimeZone> {
        base: __optional_move_assign_base::<TimeZone> {
            base: __optional_copy_assign_base::<TimeZone> {
                base: OptionalMoveBaseTrue::<TimeZone, __optional_copy_base<TimeZone>> {
                    base: __optional_copy_base::<TimeZone> {
                        base: __optional_storage_base::<TimeZone, OptionalDestructBaseTrue<TimeZone>> {
                            base: OptionalDestructBaseTrue::<TimeZone> {
                                __val: TimeZone {
                                    offset_minutes: 0,
                                    resolved_id: 0,
                                    normalized_id: 0,
                                    is_iana_id: false,
                                },
                                __engaged: false,
                            },
                            _of: PhantomData,
                        },
                    },
                    _of: PhantomData,
                },
            },
        },
    },
});

pub static NULL_PARTIAL_DATE_TIME: rt::Const<PartialDateTime> = rt::Const::new(PartialDateTime {
    date: PartialDate {
        year: optional_2::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>> {
                        base: __optional_copy_base::<i32> {
                            base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>> {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        month: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        month_code: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        day: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        era: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        era_year: optional_2::<i32> {
            base: __optional_move_assign_base::<i32> {
                base: __optional_copy_assign_base::<i32> {
                    base: OptionalMoveBaseTrue::<i32, __optional_copy_base<i32>> {
                        base: __optional_copy_base::<i32> {
                            base: __optional_storage_base::<i32, OptionalDestructBaseTrue<i32>> {
                                base: OptionalDestructBaseTrue::<i32> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        calendar: AnyCalendarKind { value: AnyCalendarKind::ISO },
    },
    time: PartialTime {
        hour: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        minute: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        second: optional_2::<u8> {
            base: __optional_move_assign_base::<u8> {
                base: __optional_copy_assign_base::<u8> {
                    base: OptionalMoveBaseTrue::<u8, __optional_copy_base<u8>> {
                        base: __optional_copy_base::<u8> {
                            base: __optional_storage_base::<u8, OptionalDestructBaseTrue<u8>> {
                                base: OptionalDestructBaseTrue::<u8> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        millisecond: optional_2::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseTrue::<u16, __optional_copy_base<u16>> {
                        base: __optional_copy_base::<u16> {
                            base: __optional_storage_base::<u16, OptionalDestructBaseTrue<u16>> {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        microsecond: optional_2::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseTrue::<u16, __optional_copy_base<u16>> {
                        base: __optional_copy_base::<u16> {
                            base: __optional_storage_base::<u16, OptionalDestructBaseTrue<u16>> {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
        nanosecond: optional_2::<u16> {
            base: __optional_move_assign_base::<u16> {
                base: __optional_copy_assign_base::<u16> {
                    base: OptionalMoveBaseTrue::<u16, __optional_copy_base<u16>> {
                        base: __optional_copy_base::<u16> {
                            base: __optional_storage_base::<u16, OptionalDestructBaseTrue<u16>> {
                                base: OptionalDestructBaseTrue::<u16> { __val: 0, __engaged: false },
                                _of: PhantomData,
                            },
                        },
                        _of: PhantomData,
                    },
                },
            },
        },
    },
});

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeRecord {
    pub hour: optional_2<f64>,
    pub minute: optional_2<f64>,
    pub second: optional_2<f64>,
    pub millisecond: optional_2<f64>,
    pub microsecond: optional_2<f64>,
    pub nanosecond: optional_2<f64>,
}

impl TimeRecord {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            hour: optional_2::from_nullopt_t(NULLOPT),
            minute: optional_2::from_nullopt_t(NULLOPT),
            second: optional_2::from_nullopt_t(NULLOPT),
            millisecond: optional_2::from_nullopt_t(NULLOPT),
            microsecond: optional_2::from_nullopt_t(NULLOPT),
            nanosecond: optional_2::from_nullopt_t(NULLOPT),
        }
    }
}

rt::forward!(TimeRecord as v8_maybe::New: new() -> Self = Self::new);

impl TimeRecord {
    /// https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    ///
    /// N.B. The spec implicitly assumes all fields are set; however
    /// we plan to call this in contexts where they are not (e.g. during
    /// .with(). Fortunately, )
    pub unsafe fn regulate(&self, isolate: Ptr<Isolate>, overflow: ArithmeticOverflow) -> Maybe<PartialTime> {
        let mut partial = *NULL_PARTIAL_TIME.p();
        // 1. If overflow is constrain, then
        if overflow.to_arithmetic_overflow_value() == ArithmeticOverflow::CONSTRAIN {
            // a. Set hour to the result of clamping hour between 0 and 23.
            if self.hour.has_value() {
                partial.hour = optional_2::from_value(clamp_integral_double_u8(*self.hour.value_mut(), 0, 23));
            }
            // b. Set minute to the result of clamping minute between 0 and 59.
            if self.minute.has_value() {
                partial.minute = optional_2::from_value(clamp_integral_double_u8(*self.minute.value_mut(), 0, 59));
            }
            // c. Set second to the result of clamping second between 0 and 59.
            if self.second.has_value() {
                partial.second = optional_2::from_value(clamp_integral_double_u8(*self.second.value_mut(), 0, 59));
            }
            // d. Set millisecond to the result of clamping millisecond between 0 and
            // 999.
            if self.millisecond.has_value() {
                partial.millisecond =
                    optional_2::from_value(clamp_integral_double_u16(*self.millisecond.value_mut(), 0, 999));
            }
            // e. Set microsecond to the result of clamping microsecond between 0 and
            // 999.
            if self.microsecond.has_value() {
                partial.microsecond =
                    optional_2::from_value(clamp_integral_double_u16(*self.microsecond.value_mut(), 0, 999));
            }
            // f. Set nanosecond to the result of clamping nanosecond between 0 and 999.
            if self.nanosecond.has_value() {
                partial.nanosecond =
                    optional_2::from_value(clamp_integral_double_u16(*self.nanosecond.value_mut(), 0, 999));
            }
        } else {
            // b. If IsValidTime(hour, minute, second, millisecond, microsecond,
            // nanosecond) is false, throw a range_error exception.
            if !is_valid_time(
                self.hour.value_or_2(Ptr::to(&mut 0)),
                self.minute.value_or_2(Ptr::to(&mut 0)),
                self.second.value_or_2(Ptr::to(&mut 0)),
                self.millisecond.value_or_2(Ptr::to(&mut 0)),
                self.microsecond.value_or_2(Ptr::to(&mut 0)),
                self.nanosecond.value_or_2(Ptr::to(&mut 0)),
            ) {
                throw_new_error_3!(
                    isolate,
                    new_range_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<22>(
                            Ptr::new(rt::literal(b"Invalid time provided\0")),
                            AllocationType::Young
                        )
                    )
                );
            }
            if self.hour.has_value() {
                partial.hour = optional_2::from_value(cast_integral_double_u8(*self.hour.value_mut()));
            }
            if self.minute.has_value() {
                partial.minute = optional_2::from_value(cast_integral_double_u8(*self.minute.value_mut()));
            }
            if self.second.has_value() {
                partial.second = optional_2::from_value(cast_integral_double_u8(*self.second.value_mut()));
            }
            if self.millisecond.has_value() {
                partial.millisecond = optional_2::from_value(cast_integral_double_u16(*self.millisecond.value_mut()));
            }
            if self.microsecond.has_value() {
                partial.microsecond = optional_2::from_value(cast_integral_double_u16(*self.microsecond.value_mut()));
            }
            if self.nanosecond.has_value() {
                partial.nanosecond = optional_2::from_value(cast_integral_double_u16(*self.nanosecond.value_mut()));
            }
        }
        just_copy_4(partial.p())
    }
}

pub unsafe fn get_partial_time_from_rust(rust_object: Ptr<CppGCManagedPtr<PlainDateTime>>) -> PartialTime {
    PartialTime {
        hour: optional_2::from_value(rust_object.arrow_mut().hour()),
        minute: optional_2::from_value(rust_object.arrow_mut().minute()),
        second: optional_2::from_value(rust_object.arrow_mut().second()),
        millisecond: optional_2::from_value(rust_object.arrow_mut().millisecond()),
        microsecond: optional_2::from_value(rust_object.arrow_mut().microsecond()),
        nanosecond: optional_2::from_value(rust_object.arrow_mut().nanosecond()),
    }
}

pub unsafe fn get_partial_time_from_rust_2(rust_object: Ptr<CppGCManagedPtr<PlainTime>>) -> PartialTime {
    PartialTime {
        hour: optional_2::from_value(rust_object.arrow_mut().hour()),
        minute: optional_2::from_value(rust_object.arrow_mut().minute()),
        second: optional_2::from_value(rust_object.arrow_mut().second()),
        millisecond: optional_2::from_value(rust_object.arrow_mut().millisecond()),
        microsecond: optional_2::from_value(rust_object.arrow_mut().microsecond()),
        nanosecond: optional_2::from_value(rust_object.arrow_mut().nanosecond()),
    }
}

pub unsafe fn get_partial_time_from_rust_3(rust_object: Ptr<CppGCManagedPtr<ZonedDateTime>>) -> PartialTime {
    PartialTime {
        hour: optional_2::from_value(rust_object.arrow_mut().hour()),
        minute: optional_2::from_value(rust_object.arrow_mut().minute()),
        second: optional_2::from_value(rust_object.arrow_mut().second()),
        millisecond: optional_2::from_value(rust_object.arrow_mut().millisecond()),
        microsecond: optional_2::from_value(rust_object.arrow_mut().microsecond()),
        nanosecond: optional_2::from_value(rust_object.arrow_mut().nanosecond()),
    }
}

/// These can eventually be replaced with methods upstream
pub unsafe fn get_partial_time(plain_time: DirectHandle<JSTemporalPlainTime>) -> PartialTime {
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust_object = plain_time.wrapped_rust());
    get_partial_time_from_rust_2(rust_object.p())
}

pub unsafe fn get_partial_time_js_temporal_plain_date_time(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> PartialTime {
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust_object = date_time.wrapped_rust());
    get_partial_time_from_rust(rust_object.p())
}

pub unsafe fn get_partial_time_js_temporal_zoned_date_time(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> PartialTime {
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust_object = zoned_date_time.wrapped_rust());
    get_partial_time_from_rust_3(rust_object.p())
}

pub unsafe fn get_partial_date_from_rust(rust_object: Ptr<CppGCManagedPtr<PlainDate>>) -> PartialDate {
    PartialDate {
        year: optional_2::from_value(rust_object.arrow_mut().year()),
        month: optional_2::from_value(rust_object.arrow_mut().month()),
        month_code: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        day: optional_2::from_value(rust_object.arrow_mut().day()),
        era: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        era_year: optional_2::from_nullopt_t(NULLOPT),
        calendar: rust_object.arrow_mut().calendar().kind(),
    }
}

pub unsafe fn get_partial_date_from_rust_2(rust_object: Ptr<CppGCManagedPtr<PlainDateTime>>) -> PartialDate {
    PartialDate {
        year: optional_2::from_value(rust_object.arrow_mut().year()),
        month: optional_2::from_value(rust_object.arrow_mut().month()),
        month_code: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        day: optional_2::from_value(rust_object.arrow_mut().day()),
        era: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        era_year: optional_2::from_nullopt_t(NULLOPT),
        calendar: rust_object.arrow_mut().calendar().kind(),
    }
}

pub unsafe fn get_partial_date_from_rust_3(rust_object: Ptr<CppGCManagedPtr<ZonedDateTime>>) -> PartialDate {
    PartialDate {
        year: optional_2::from_value(rust_object.arrow_mut().year()),
        month: optional_2::from_value(rust_object.arrow_mut().month()),
        month_code: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        day: optional_2::from_value(rust_object.arrow_mut().day()),
        era: string_view { __data: Ptr::new(rt::EMPTY.as_ptr()), __size: 0, _of: PhantomData },
        era_year: optional_2::from_nullopt_t(NULLOPT),
        calendar: rust_object.arrow_mut().calendar().kind(),
    }
}

pub unsafe fn get_partial_date(plain_date: DirectHandle<JSTemporalPlainDate>) -> PartialDate {
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust_object = plain_date.wrapped_rust());
    get_partial_date_from_rust(rust_object.p())
}

pub unsafe fn get_partial_date_js_temporal_plain_date_time(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> PartialDate {
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust_object = date_time.wrapped_rust());
    get_partial_date_from_rust_2(rust_object.p())
}

pub unsafe fn get_partial_date_js_temporal_zoned_date_time(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> PartialDate {
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust_object = zoned_date_time.wrapped_rust());
    get_partial_date_from_rust_3(rust_object.p())
}

pub unsafe fn get_partial_date_time(plain_date: DirectHandle<JSTemporalPlainDate>) -> PartialDateTime {
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust_object = plain_date.wrapped_rust());
    PartialDateTime { date: get_partial_date_from_rust(rust_object.p()), time: *NULL_PARTIAL_TIME.p() }
}

pub unsafe fn get_partial_date_time_js_temporal_plain_date_time(
    date_time: DirectHandle<JSTemporalPlainDateTime>,
) -> PartialDateTime {
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust_object = date_time.wrapped_rust());
    PartialDateTime {
        date: get_partial_date_from_rust_2(rust_object.p()),
        time: get_partial_time_from_rust(rust_object.p()),
    }
}

pub unsafe fn get_partial_date_time_js_temporal_zoned_date_time(
    zoned_date_time: DirectHandle<JSTemporalZonedDateTime>,
) -> PartialDateTime {
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust_object = zoned_date_time.wrapped_rust());
    PartialDateTime {
        date: get_partial_date_from_rust_3(rust_object.p()),
        time: get_partial_time_from_rust_3(rust_object.p()),
    }
}

/// Helper for to_temporal_partial_duration_record
/// Maybe<std::optional> since the Maybe handles errors and the optional handles
/// missing fields
pub unsafe fn get_single_duration_field(
    isolate: Ptr<Isolate>,
    duration_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
) -> Maybe<optional_2<f64>> {
    let mut val = DirectHandle::<Object, Handle<Object>>::new();
    //  Let val be ? Get(temporalDurationLike, fieldName).
    if !JSReceiver::get_property(isolate, duration_like, DirectHandle::from_direct_handle(field_name))
        .to_direct_handle(val.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // c. If val is not undefined, then
    if is_undefined_object(val.deref_object()) {
        just(optional_2::<f64>::from_nullopt_t(NULLOPT))
    } else {
        let mut field = 0.0f64;
        // 5. If val is not undefined, set result.[[val]] to
        // ?to_integer_if_integral(val).
        if !to_integer_if_integral(isolate, val).to(field.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        just(optional_2::from_value_2(field))
    }
}

/// get_single_duration_field, but also casts into an integer, erroring if out of
/// range.
///
/// Can be removed once https://github.com/boa-dev/temporal/issues/189 has been
/// fixed.
pub unsafe fn get_single_duration_field_integer(
    isolate: Ptr<Isolate>,
    duration_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
) -> Maybe<optional_2<isize>> {
    let mut ret_opt = optional_2::<f64>::new();
    if !get_single_duration_field(isolate, duration_like, field_name).to_optional(ret_opt.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    if ret_opt.has_value() {
        let ret_ = *ret_opt.value_mut();
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            _,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(ret_)
        {
            throw_new_error_3!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<29>(
                        Ptr::new(rt::literal(b"Duration field out of range.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        just(optional_2::<isize>::from_value(rt::f64_to_isize(ret_)))
    } else {
        just(optional_2::<isize>::from_nullopt_t(NULLOPT))
    }
}

pub unsafe fn to_offset_string_plain(p0: *mut Maybe<string>, p1: *mut Isolate, p2: usize) {
    to_offset_string(Ptr::new(p0), Ptr::new(p1), rt::same_bytes(p2))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-tooffsetstring
pub unsafe fn to_offset_string(
    ret: Ptr<Maybe<string>>,
    isolate: Ptr<Isolate>,
    argument: DirectHandle<Object, Handle<Object>>,
) {
    // 1. Let offset be ?ToPrimitive(argument, string).
    let mut offset_prim = DirectHandle::<Object, Handle<Object>>::new();
    if is_js_receiver(argument.deref_object()) {
        if !JSReceiver::to_primitive_direct_handle(
            isolate,
            cast::<JSReceiver, Object, _, _>(argument),
            ToPrimitiveHint::String,
        )
        .to_direct_handle_ptr(offset_prim.p())
        {
            rt::dcheck!(isolate.has_exception());
            *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
            return;
        }
    } else {
        offset_prim = argument;
    }
    // 2. If offset is not a String, throw a TypeError exception.
    if !is_string(offset_prim.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<23>(
                    Ptr::new(rt::literal(b"Offset must be string.\0")),
                    AllocationType::Young
                )
            ),
            ret
        );
    }
    // 3. Perform ?ParseDateTimeUTCOffset(offset).
    let offset_str = cast::<String, Object, _, DirectHandle<String>>(offset_prim);
    rt::object!(string, offset = offset_str.to_std_string());
    // TODO(manishearth) this has a minor unnecessary cost of allocating a
    // TimeZone, but it can be obviated once
    // https://github.com/boa-dev/temporal/issues/330 is fixed.
    if extract_rust_result_time_zone(
        isolate,
        Ptr::to(&mut TimeZone::try_from_offset_str(offset.to_basic_string_view())),
    )
    .is_empty_2()
    {
        rt::dcheck!(isolate.has_exception());
        *ret.m() = Maybe::from_null_maybe_type(NULL_MAYBE);
        return;
    }
    just_5(ret, offset);
}

pub unsafe fn to_temporal_time_zone_identifier(
    isolate: Ptr<Isolate>,
    tz_like: DirectHandle<Object, Handle<Object>>,
) -> Maybe<TimeZone> {
    // 1. If temporalTimeZoneLike is an Object, then
    // a. If temporalTimeZoneLike has an [[InitializedTemporalZonedDateTime]]
    // internal slot, then
    if heap_object::is_js_temporal_zoned_date_time(tz_like.deref_object()) {
        // i. Return temporalTimeZoneLike.[[TimeZone]].
        return just_4(Ptr::to(
            &mut Ptr::to(
                &mut rt::scoped(
                    cast::<JSTemporalZonedDateTime, Object, _, DirectHandle<JSTemporalZonedDateTime>>(tz_like)
                        .wrapped_rust(),
                )
                .0,
            )
            .arrow_mut()
            .timezone(),
        ));
    }
    // 2. If temporalTimeZoneLike is not a String, throw a TypeError exception.
    if !is_string(tz_like.deref_object()) {
        throw_new_error_2!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<50>(
                    Ptr::new(rt::literal(b"Time zone must be string or ZonedDateTime object.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let str_ = cast::<String, Object, _, DirectHandle<String>>(tz_like);
    rt::object!(string, std_str = str_.to_std_string());
    extract_rust_result_time_zone(
        isolate,
        Ptr::to(&mut TimeZone::try_from_str_with_provider(std_str.to_basic_string_view(), time_zone_provider())),
    )
}

pub unsafe fn to_temporal_time_zone_identifier_plain(p0: *mut Isolate, p1: usize) -> Maybe<TimeZone> {
    to_temporal_time_zone_identifier(Ptr::new(p0), rt::same_bytes(p1))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalpartialdurationrecord
pub unsafe fn to_temporal_partial_duration_record(
    isolate: Ptr<Isolate>,
    duration_like_obj: DirectHandle<Object, Handle<Object>>,
) -> Maybe<PartialDuration> {
    let factory = isolate.factory();
    // 1. If temporalDurationLike is not an Object, then
    if !is_js_receiver(duration_like_obj.deref_object()) {
        // a. Throw a TypeError exception.
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<25>(
                            Ptr::new(rt::literal(b"Must provide a duration.\0")),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    let duration_like = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(duration_like_obj);
    // 2. Let result be a new partial Duration Record with each field set to
    // undefined.
    let mut result = PartialDuration {
        years: optional_2::from_nullopt_t(NULLOPT),
        months: optional_2::from_nullopt_t(NULLOPT),
        weeks: optional_2::from_nullopt_t(NULLOPT),
        days: optional_2::from_nullopt_t(NULLOPT),
        hours: optional_2::from_nullopt_t(NULLOPT),
        minutes: optional_2::from_nullopt_t(NULLOPT),
        seconds: optional_2::from_nullopt_t(NULLOPT),
        milliseconds: optional_2::from_nullopt_t(NULLOPT),
        microseconds: optional_2::from_nullopt_t(NULLOPT),
        nanoseconds: optional_2::from_nullopt_t(NULLOPT),
    };
    // Steps 3-14: get each field in alphabetical order

    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.days_string()),
    )
    .to_optional(result.days.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.hours_string()),
    )
    .to_optional(result.hours.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.microseconds_string()),
    )
    .to_optional(result.microseconds.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.milliseconds_string()),
    )
    .to_optional(result.milliseconds.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.minutes_string()),
    )
    .to_optional(result.minutes.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.months_string()),
    )
    .to_optional(result.months.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.nanoseconds_string()),
    )
    .to_optional(result.nanoseconds.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.seconds_string()),
    )
    .to_optional(result.seconds.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.weeks_string()),
    )
    .to_optional(result.weeks.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    if !get_single_duration_field_integer(
        isolate,
        duration_like,
        DirectHandle::from_handle_internalized_string(factory.years_string()),
    )
    .to_optional(result.years.p())
    {
        rt::dcheck!(isolate.has_exception());
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    // 24. If years is undefined, and months is undefined, and weeks is undefined,
    // and days is undefined, and hours is undefined, and minutes is undefined,
    // and seconds is undefined, and milliseconds is undefined, and microseconds
    // is undefined, and nanoseconds is undefined, throw a type_error exception.

    if !result.years.has_value()
        && !result.months.has_value()
        && !result.weeks.has_value()
        && !result.days.has_value()
        && !result.hours.has_value()
        && !result.minutes.has_value()
        && !result.seconds.has_value()
        && !result.milliseconds.has_value()
        && !result.microseconds.has_value()
        && !result.nanoseconds.has_value()
    {
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<43>(
                            Ptr::new(rt::literal(b"Did not provide any valid Duration fields.\0")),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        rt::local!(v = Maybe::<PartialDuration>::construct_from_null_maybe_type(NULL_MAYBE));
        return *v;
    }
    just_copy_5(result.p())
}

/// Helper for to_temporal_time_record
/// Maybe<std::optional> since the Maybe handles errors and the optional handles
/// missing fields
pub unsafe fn get_single_time_record_field(
    isolate: Ptr<Isolate>,
    time_like: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: Ptr<bool>,
) -> Maybe<optional_2<f64>> {
    let mut val = DirectHandle::<Object, Handle<Object>>::new();
    //  Let v be ?Get(temporalTimeLike, field_name).
    if !JSReceiver::get_property(isolate, time_like, DirectHandle::from_direct_handle(field_name))
        .to_direct_handle(val.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // If val is not undefined, then
    if !is_undefined_object(val.deref_object()) {
        let mut field = 0.0f64;
        // 5. a. Set result.[[Hour]] to ?ToIntegerWithTruncation(hour).
        if !to_integer_with_truncation(isolate, val).to(field.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // b. Set any to true.
        *any.m() = true;
        just(optional_2::from_value_2(field))
    } else {
        just(optional_2::<f64>::from_nullopt_t(NULLOPT))
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-ispartialtemporalobject
pub unsafe fn is_partial_temporal_object(
    isolate: Ptr<Isolate>,
    value: DirectHandle<Object, Handle<Object>>,
) -> Maybe<bool> {
    // 1. If value is not an Object, return false.
    if !is_heap_object(value.deref_object()) {
        return just(false);
    }
    let instance_type = cast::<HeapObject, Object, _, TaggedHeapObject>(value.deref_object()).map().instance_type();
    if !instance_type::is_js_receiver(instance_type) {
        return just(false);
    }
    let value_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(value);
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
        return just(false);
    }
    // 3. Let calendarProperty be ? Get(value, "calendar").
    let mut cal = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_on_exception_5!(
        cal.p(),
        JSReceiver::get_property(
            isolate,
            value_recvr,
            DirectHandle::from_handle_internalized_string(isolate.factory().calendar_string())
        )
    );
    // 4. If calendarProperty is not undefined, return false.
    if !is_undefined_object(cal.deref_object()) {
        return just(false);
    }
    // 5. Let timeZoneProperty be ? Get(value, "timeZone").
    let mut tz = DirectHandle::<Object, Handle<Object>>::new();
    assign_return_on_exception_5!(
        tz.p(),
        JSReceiver::get_property(
            isolate,
            value_recvr,
            DirectHandle::from_handle_internalized_string(isolate.factory().time_zone_string())
        )
    );
    // 6. If timeZoneProperty is not undefined, return false.
    if !is_undefined_object(tz.deref_object()) {
        return just(false);
    }
    // 7. return true
    just(true)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltimerecord
pub unsafe fn to_temporal_time_record(
    isolate: Ptr<Isolate>,
    time_like: DirectHandle<JSReceiver>,
    method_name: Ptr<i8>,
    completeness: Completeness,
) -> Maybe<TimeRecord> {
    let factory = isolate.factory();
    // 2. If completeness is complete, then
    // a. Let result be a new TemporalTimeLike Record with each field set to 0.
    // 3. Else,
    // a. Let result be a new TemporalTimeLike Record with each field set to
    // unset.
    let mut result: TimeRecord = if matches!(completeness, Completeness::Partial) {
        TimeRecord {
            hour: optional_2::from_nullopt_t(NULLOPT),
            minute: optional_2::from_nullopt_t(NULLOPT),
            second: optional_2::from_nullopt_t(NULLOPT),
            millisecond: optional_2::from_nullopt_t(NULLOPT),
            microsecond: optional_2::from_nullopt_t(NULLOPT),
            nanosecond: optional_2::from_nullopt_t(NULLOPT),
        }
    } else {
        TimeRecord {
            hour: optional_2::<f64>::from_value_i32(0),
            minute: optional_2::<f64>::from_value_i32(0),
            second: optional_2::<f64>::from_value_i32(0),
            millisecond: optional_2::<f64>::from_value_i32(0),
            microsecond: optional_2::<f64>::from_value_i32(0),
            nanosecond: optional_2::<f64>::from_value_i32(0),
        }
    };
    let mut any = false;
    // Steps 3-14: get each field in alphabetical order

    if !get_single_time_record_field(
        isolate,
        time_like,
        DirectHandle::from_handle_internalized_string(factory.hour_string()),
        any.p(),
    )
    .to_optional(result.hour.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    if !get_single_time_record_field(
        isolate,
        time_like,
        DirectHandle::from_handle_internalized_string(factory.microsecond_string()),
        any.p(),
    )
    .to_optional(result.microsecond.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    if !get_single_time_record_field(
        isolate,
        time_like,
        DirectHandle::from_handle_internalized_string(factory.millisecond_string()),
        any.p(),
    )
    .to_optional(result.millisecond.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    if !get_single_time_record_field(
        isolate,
        time_like,
        DirectHandle::from_handle_internalized_string(factory.minute_string()),
        any.p(),
    )
    .to_optional(result.minute.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    if !get_single_time_record_field(
        isolate,
        time_like,
        DirectHandle::from_handle_internalized_string(factory.nanosecond_string()),
        any.p(),
    )
    .to_optional(result.nanosecond.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    if !get_single_time_record_field(
        isolate,
        time_like,
        DirectHandle::from_handle_internalized_string(factory.second_string()),
        any.p(),
    )
    .to_optional(result.second.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    if !any {
        throw_new_error_3!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<38>(
                    Ptr::new(rt::literal(b"Must specify at least one time field.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    just_copy_4(result.p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DateRecord {
    pub year: optional_2<f64>,
    pub month: optional_2<f64>,
    pub month_code: OptionalStringBasicString,
    pub day: optional_2<f64>,
    pub era: OptionalStringBasicString,
    pub era_year: optional_2<f64>,
    pub calendar: AnyCalendarKind,
}

impl DateRecord {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().year = optional_2::<f64>::new();
        self.m().month = optional_2::<f64>::new();
        self.m().month_code = OptionalStringBasicString::new();
        self.m().day = optional_2::<f64>::new();
        self.m().era = OptionalStringBasicString::new();
        self.m().era_year = optional_2::<f64>::new();
        self.m().calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().year = other.year;
        self.m().month = other.month;
        self.month_code.construct_move(other.month_code.p());
        self.m().day = other.day;
        self.era.construct_move(other.era.p());
        self.m().era_year = other.era_year;
        self.m().calendar = other.calendar;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().year = other.year;
        self.m().month = other.month;
        self.month_code.assign_move_string(other.month_code.p());
        self.m().day = other.day;
        self.era.assign_move_string(other.era.p());
        self.m().era_year = other.era_year;
        self.m().calendar = other.calendar;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.era.destroy();
        self.month_code.destroy();
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-regulatetime
    ///
    /// N.B. The spec implicitly assumes all fields are set; however
    /// we plan to call this in contexts where they are not (e.g. during
    /// .with(). Fortunately, )
    pub unsafe fn regulate(&self, isolate: Ptr<Isolate>, overflow: ArithmeticOverflow) -> Maybe<PartialDate> {
        let mut partial = *NULL_PARTIAL_DATE.p();
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.month_code.base) {
            partial.month_code = self.month_code.value_mut().to_basic_string_view();
        }
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.era.base) {
            partial.era = self.era.value_mut().to_basic_string_view();
        }
        partial.calendar = self.calendar;
        // 1. If overflow is constrain, then
        if overflow.to_arithmetic_overflow_value() == ArithmeticOverflow::CONSTRAIN {
            if self.year.has_value() {
                partial.year = optional_2::from_value(clamp_integral_double_to_range_i32(*self.year.value_mut()));
            }
            if self.month.has_value() {
                partial.month.assign_value(clamp_integral_double_to_range_i8(*self.month.value_mut()));
            }
            if self.day.has_value() {
                partial.day.assign_value(clamp_integral_double_to_range_i8(*self.day.value_mut()));
            }
            if self.era_year.has_value() {
                partial.era_year =
                    optional_2::from_value(clamp_integral_double_to_range_i32(*self.era_year.value_mut()));
            }
        } else {
            if self.year.has_value() {
                let mut result: i32 = 0;
                if !check_double_in_range::<i32, DstRangeRelationToSrcRangeImpl<i32, f64>>(
                    isolate,
                    *self.year.value_mut(),
                )
                .to(result.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::from_null_maybe_type(NULL_MAYBE);
                }
                partial.year = optional_2::from_value_2(result);
            }
            if self.month.has_value() {
                let mut result: u8 = 0;
                if !check_double_in_range::<u8, DstRangeRelationToSrcRangeImplUnsigned<u8, f64>>(
                    isolate,
                    *self.month.value_mut(),
                )
                .to(result.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::from_null_maybe_type(NULL_MAYBE);
                }
                partial.month = optional_2::from_value_2(result);
            }
            if self.day.has_value() {
                let mut result: u8 = 0;
                if !check_double_in_range::<u8, DstRangeRelationToSrcRangeImplUnsigned<u8, f64>>(
                    isolate,
                    *self.day.value_mut(),
                )
                .to(result.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::from_null_maybe_type(NULL_MAYBE);
                }
                partial.day = optional_2::from_value_2(result);
            }
            if self.era_year.has_value() {
                let mut result: i32 = 0;
                if !check_double_in_range::<i32, DstRangeRelationToSrcRangeImpl<i32, f64>>(
                    isolate,
                    *self.era_year.value_mut(),
                )
                .to(result.p())
                {
                    rt::dcheck!(isolate.has_exception());
                    return Maybe::from_null_maybe_type(NULL_MAYBE);
                }
                partial.era_year = optional_2::from_value_2(result);
            }
        }
        just_copy_4(partial.p())
    }
}

/// Returned by prepare_calendar_fields
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CombinedRecord {
    pub date: DateRecord,
    pub time: TimeRecord,
    pub offset: OptionalStringBasicString,
    pub time_zone: optional_3<TimeZone>,
}

impl CombinedRecord {
    #[inline]
    pub unsafe fn construct(&self) {
        self.date.construct();
        self.m().time = TimeRecord::new();
        self.m().offset = OptionalStringBasicString::new();
        self.m().time_zone = optional_3::<TimeZone>::new();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.date.construct_move(other.date.p());
        self.m().time = other.time;
        self.offset.construct_move(other.offset.p());
        self.m().time_zone = other.time_zone;
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.date.assign_move(other.date.p());
        self.m().time = other.time;
        self.offset.assign_move_string(other.offset.p());
        self.m().time_zone = other.time_zone;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.offset.destroy();
        self.date.destroy();
    }
}

impl rt::Destroy for CombinedRecord {
    #[inline(always)]
    unsafe fn destroy(this: *mut CombinedRecord) { CombinedRecord::destroy(&*this) }
}

impl CombinedRecord {
    // DCHECK(!offset.has_value() && !time_zone.has_value());
    // DCHECK(!time.hour.has_value() && !time.minute.has_value() && !time.second.has_value() &&
    //     !time.millisecond.has_value() && !time.microsecond.has_value() && !time.nanosecond.has_value());
    pub unsafe fn regulate(&self, isolate: Ptr<Isolate>, overflow: ArithmeticOverflow) -> Maybe<PartialDate> {
        self.date.regulate(isolate, overflow)
    }

    // DCHECK(!offset.has_value() && !time_zone.has_value());
    // DCHECK(!date.year.has_value() && !date.month.has_value() && date.month_code == "" && !date.day.has_value()
    //     && date.era == "" && !date.era_year.has_value() && date.calendar == temporal_rs::AnyCalendarKind::ISO);
    pub unsafe fn regulate_partial_time(
        &self,
        isolate: Ptr<Isolate>,
        overflow: ArithmeticOverflow,
    ) -> Maybe<PartialTime> {
        self.time.regulate(isolate, overflow)
    }

    pub unsafe fn regulate_partial_date_time(
        &self,
        isolate: Ptr<Isolate>,
        overflow: ArithmeticOverflow,
    ) -> Maybe<PartialDateTime> {
        // DCHECK(!offset.has_value() && !time_zone.has_value());
        let mut regulated_date = *NULL_PARTIAL_DATE.p();
        if !self.date.regulate(isolate, overflow).to_partial_date(regulated_date.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        let mut regulated_time = *NULL_PARTIAL_TIME.p();
        if !self.time.regulate(isolate, overflow).to_ptr(regulated_time.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        just_4(Ptr::to(&mut PartialDateTime { date: regulated_date, time: regulated_time }))
    }

    pub unsafe fn regulate_partial_zoned_date_time(
        &self,
        isolate: Ptr<Isolate>,
        overflow: ArithmeticOverflow,
    ) -> Maybe<PartialZonedDateTime> {
        let mut regulated_date = *NULL_PARTIAL_DATE.p();
        if !self.date.regulate(isolate, overflow).to_partial_date(regulated_date.p()) {
            rt::dcheck!(isolate.has_exception());
            rt::local!(v = Maybe::<PartialZonedDateTime>::construct_from_null_maybe_type(NULL_MAYBE));
            return *v;
        }
        let mut regulated_time = *NULL_PARTIAL_TIME.p();
        if !self.time.regulate(isolate, overflow).to_ptr(regulated_time.p()) {
            rt::dcheck!(isolate.has_exception());
            rt::local!(v = Maybe::<PartialZonedDateTime>::construct_from_null_maybe_type(NULL_MAYBE));
            return *v;
        }
        let record = PartialZonedDateTime {
            date: regulated_date,
            time: regulated_time,
            offset: optional_3::from_nullopt_t(NULLOPT),
            timezone: optional_3::from_nullopt_t(NULLOPT),
        };
        if self.time_zone.base.has_value_2() {
            record.timezone.assign_value_4::<Ptr<TimeZone>>(self.time_zone.value_mut_2());
        }
        if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(&self.offset.base) {
            record.offset.assign_value_5(self.offset.value_mut());
        }
        just_copy_5(record.p())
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
pub unsafe fn bitor(lhs: CalendarFieldsFlag, rhs: CalendarFieldsFlag) -> BytecodeGraphBuilderFlags {
    flags::bitor(BytecodeGraphBuilderFlags::from_flag(lhs), rhs)
}

pub const ALL_DATE_FLAGS: BytecodeGraphBuilderFlags = BytecodeGraphBuilderFlags { mask: 7, _of: PhantomData };

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RequiredFields {
    None,
    Partial,
    TimeZone,
}

pub trait MoveTo<T>: Sized {
    unsafe fn move_to(&self, out: Ptr<T>) -> bool;
}

/// A single run of the prepare_calendar_fields iteration (Step 9, substeps a-c,
/// NOT d) Returns whether or not the field was found. Does not handle the case
/// when the field is not found.
pub unsafe fn get_single_calendar_field<OutType: Copy>(
    isolate: Ptr<Isolate>,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: Ptr<bool>,
    output: Ptr<OutType>,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> Maybe<OutType>>,
) -> Maybe<bool>
where
    Maybe<OutType>: MoveTo<OutType>,
{
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_5!(
        value.p(),
        JSReceiver::get_property(isolate, fields, DirectHandle::from_direct_handle(field_name))
    );
    // c. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // i. Set any to true.
        *any.m() = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if !<Maybe<OutType> as MoveTo<OutType>>::move_to(
            &Ptr::to(&mut rt::known(conversion_func)(isolate.raw(), rt::same_bytes(value))),
            output,
        ) {
            // DCHECK((isolate)->has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        return just(true);
    }
    just(false)
}

pub unsafe fn get_single_calendar_field_string(
    isolate: Ptr<Isolate>,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: Ptr<bool>,
    output: Ptr<string>,
    conversion_func: Option<unsafe fn(*mut Maybe<string>, *mut Isolate, usize)>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_5!(
        value.p(),
        JSReceiver::get_property(isolate, fields, DirectHandle::from_direct_handle(field_name))
    );
    // c. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // i. Set any to true.
        *any.m() = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if {
            rt::temp!(t, Maybe<string>);
            rt::known(conversion_func)(t.p().raw(), isolate.raw(), rt::same_bytes(value));
            !t.live().move_to(output)
        } {
            // DCHECK((isolate)->has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        return just(true);
    }
    just(false)
}

/// Same as above but for DirectHandles
pub unsafe fn get_single_calendar_field_string_2(
    isolate: Ptr<Isolate>,
    fields: DirectHandle<JSReceiver>,
    field_name: DirectHandle<String>,
    any: Ptr<bool>,
    output: Ptr<DirectHandle<String>>,
    conversion_func: Option<unsafe fn(*mut Isolate, usize) -> MaybeDirectHandle<String>>,
) -> Maybe<bool> {
    // b. Let value be ?Get(fields, property).
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_5!(
        value.p(),
        JSReceiver::get_property(isolate, fields, DirectHandle::from_direct_handle(field_name))
    );
    // c. If value is not undefined, then
    if !is_undefined_object(value.deref_object()) {
        // i. Set any to true.
        *any.m() = true;
        // ii. Let Conversion be the Conversion value of the same row.
        // (perform conversion)
        // ix. Set result's field whose name is given in the Field Name column of
        // the same row to value.
        if !rt::known(conversion_func)(isolate.raw(), rt::same_bytes(value)).to(output) {
            // DCHECK((isolate)->has_exception());
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        return just(true);
    }
    just(false)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-preparecalendarfields
pub unsafe fn prepare_calendar_fields(
    ret: Ptr<Maybe<CombinedRecord>>,
    isolate: Ptr<Isolate>,
    kind: AnyCalendarKind,
    fields: DirectHandle<JSReceiver>,
    which_fields: BytecodeGraphBuilderFlags,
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
    result.m().date.calendar = kind;
    // 7. Let any be false.
    let mut any = false;
    if bitand_4(which_fields, calendar_fields_flag::DAY).to_mask_type() != 0 {
        let mut day = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().day_string()),
            any.p(),
            day.p(),
            Some(to_positive_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().date.day = optional_2::from_value_2(day);
        }
    }
    if calendar_uses_eras && bitand_4(which_fields, calendar_fields_flag::YEAR_FIELDS).to_mask_type() != 0 {
        let mut era = <DirectHandle<String>>::new();
        let mut found = false;
        if !get_single_calendar_field_string_2(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().era_string()),
            any.p(),
            era.p(),
            Some(Object::to_string_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            rt::object!(string, t = era.to_std_string());
            result.date.era.assign_value_string_basic_string_2(t);
        }
    }
    if calendar_uses_eras && bitand_4(which_fields, calendar_fields_flag::YEAR_FIELDS).to_mask_type() != 0 {
        let mut era_year = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().era_year_string()),
            any.p(),
            era_year.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().date.era_year = optional_2::from_value_2(era_year);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::TIME_FIELDS).to_mask_type() != 0 {
        let mut hour = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().hour_string()),
            any.p(),
            hour.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().time.hour = optional_2::from_value_2(hour);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::TIME_FIELDS).to_mask_type() != 0 {
        let mut microsecond = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().microsecond_string()),
            any.p(),
            microsecond.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().time.microsecond = optional_2::from_value_2(microsecond);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::TIME_FIELDS).to_mask_type() != 0 {
        let mut millisecond = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().millisecond_string()),
            any.p(),
            millisecond.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().time.millisecond = optional_2::from_value_2(millisecond);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::TIME_FIELDS).to_mask_type() != 0 {
        let mut minute = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().minute_string()),
            any.p(),
            minute.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().time.minute = optional_2::from_value_2(minute);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::MONTH_FIELDS).to_mask_type() != 0 {
        let mut month = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().month_string()),
            any.p(),
            month.p(),
            Some(to_positive_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().date.month = optional_2::from_value_2(month);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::MONTH_FIELDS).to_mask_type() != 0 {
        rt::scoped!(string, month_code = string::new());
        let mut found = false;
        if !get_single_calendar_field_string(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().month_code_string()),
            any.p(),
            month_code.p(),
            Some(to_month_code_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.date.month_code.assign_value_string_basic_string_2(month_code.p());
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::TIME_FIELDS).to_mask_type() != 0 {
        let mut nanosecond = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().nanosecond_string()),
            any.p(),
            nanosecond.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().time.nanosecond = optional_2::from_value_2(nanosecond);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::OFFSET).to_mask_type() != 0 {
        rt::scoped!(string, offset = string::new());
        let mut found = false;
        if !get_single_calendar_field_string(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().offset_string()),
            any.p(),
            offset.p(),
            Some(to_offset_string_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.offset.assign_value_string_basic_string_2(offset.p());
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::TIME_FIELDS).to_mask_type() != 0 {
        let mut second = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().second_string()),
            any.p(),
            second.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().time.second = optional_2::from_value_2(second);
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::TIME_ZONE).to_mask_type() != 0 {
        let mut time_zone = rt::room!(TimeZone);
        let mut found = false;
        if !Ptr::to(&mut get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().time_zone_string()),
            any.p(),
            time_zone.p(),
            Some(to_temporal_time_zone_identifier_plain),
        ))
        .move_to_ptr(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.time_zone.assign_value_4::<TimeZone>(time_zone.p());
        }
        if !found && matches!(required_fields, RequiredFields::TimeZone) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_handle(
                            MessageTemplate::Temporal,
                            isolate
                                .factory()
                                .new_string_from_static_chars::<24>(TIME_ZONE_MISSING.p(), AllocationType::Young),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
    }
    if bitand_4(which_fields, calendar_fields_flag::YEAR_FIELDS).to_mask_type() != 0 {
        let mut year = 0.0f64;
        let mut found = false;
        if !get_single_calendar_field(
            isolate,
            fields,
            DirectHandle::from_handle_internalized_string(isolate.factory().year_string()),
            any.p(),
            year.p(),
            Some(to_integer_with_truncation_plain),
        )
        .to(found.p())
        {
            rt::dcheck!(isolate.has_exception());
            ret.construct_from_null_maybe_type(NULL_MAYBE);
            return;
        }
        if found {
            result.m().date.year = optional_2::from_value_2(year);
        }
    }
    // 10. If requiredFieldNames is partial and any is false, then
    if matches!(required_fields, RequiredFields::Partial) && !any {
        // a. Throw a TypeError exception.
        isolate.throw(
            TaggedObject::from_tagged_impl(
                isolate
                    .factory()
                    .new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<42>(
                            Ptr::new(rt::literal(b"Must specify at least one calendar field.\0")),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
            ),
            Ptr::null(),
            false,
        );
        ret.construct_from_null_maybe_type(NULL_MAYBE);
        return;
    }
    just_3(ret, result);
}

// ====== System time ======

/// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn utc_time_zone_inner() -> TimeZone {
    let result = TimeZone::utc_with_provider(time_zone_provider());
    if result.is_ok() {
        return *Ptr::to(&mut result.ok_time_zone()).value_move_2();
    }
    // TODO(Manishearth) use https://github.com/boa-dev/temporal/pull/554 instead
    // when we can
    TimeZone::zero()
}

/// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier
pub unsafe fn utc_time_zone() -> TimeZone {
    if UTC_TZ_GUARD.begin() {
        *UTC_TZ.p().m() = utc_time_zone_inner();
        UTC_TZ_GUARD.end();
    }
    *UTC_TZ.p()
}

pub static UTC_TZ: rt::Global<TimeZone> = rt::Global::zeroed();

pub static UTC_TZ_GUARD: rt::StaticGuard = rt::StaticGuard::new();

// https://tc39.es/proposal-temporal/#sec-systemtimezoneidentifier

pub unsafe fn system_time_zone_identifier() -> TimeZone {
    rt::object!(string, tz_str = Intl::default_time_zone());
    let tz = Ptr::to(&mut TimeZone::try_from_identifier_str_with_provider(
        tz_str.to_basic_string_view(),
        time_zone_provider(),
    ))
    .ok_time_zone();
    if tz.base.has_value_2() {
        return *tz.value_move_2();
    }
    utc_time_zone()
}

#[cfg(not(feature = "libv8.so"))]
/// https://tc39.es/proposal-temporal/#sec-temporal-systemutcepochnanoseconds
pub unsafe fn system_utc_epoch_nanoseconds(isolate: Ptr<Isolate>) -> I128Nanoseconds {
    let context = <DirectHandle<NativeContext>>::from_handle(isolate.native_context());
    if !is_undefined_object(context.temporal_get_epoch_nanoseconds_callback()) {
        let callback = to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
            isolate,
            context.temporal_get_epoch_nanoseconds_callback(),
        );
        let api_context = Utils::to_local_native_context(context);
        let ns_int: isize = rt::known(callback)(rt::same_bytes(api_context));
        let ns = Int128::from_isize(ns_int);
        return I128Nanoseconds {
            high: uint128_high64(Uint128::from_int128(ns)),
            low: uint128_low64(Uint128::from_int128(ns)),
        };
    }
    let ms = V8::get_current_platform().current_clock_time_milliseconds_high_resolution();
    let mut int_part = 0.0f64;
    let frac_part: f64 = rt::math::modf(ms, int_part.p().raw());
    let ns = mul(Int128::from_isize(rt::f64_to_isize(int_part)), Int128::new(1_000_000));
    ns.add_assign(Int128::from_isize(rt::f64_to_isize(rt::math::round(frac_part * 1e06))));
    I128Nanoseconds { high: uint128_high64(Uint128::from_int128(ns)), low: uint128_low64(Uint128::from_int128(ns)) }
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
    isolate: Ptr<Isolate>,
    temporal_time_zone_like: DirectHandle<Object, Handle<Object>>,
) -> Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>> {
    let mut time_zone = rt::room!(TimeZone);
    // 1. If temporalTimeZoneLike is undefined, then
    if is_undefined_object(temporal_time_zone_like.deref_object()) {
        // a. Let timeZone be SystemTimeZoneIdentifier().
        time_zone = system_time_zone_identifier();
        // 2. Else,
    } else {
        // a. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        if !Ptr::to(&mut to_temporal_time_zone_identifier(isolate, temporal_time_zone_like)).move_to(time_zone.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
        }
    }
    // 3. Let ns be SystemUTCEpochNanoseconds().
    let ns = system_utc_epoch_nanoseconds(isolate);
    // 4. Return ! CreateTemporalZonedDateTime(ns, timeZone, "iso8601").
    // TODO(manishearth) we can avoid the multiple layers of allocation here
    // once https://github.com/boa-dev/temporal/pull/359 lands.
    rt::scoped!(unique_ptr<Instant, default_delete<Instant>>, instant = unique_ptr::<Instant, default_delete<Instant>>::new());
    if {
        rt::temp!(t, ResultInstant);
        Instant::try_new(t.p(), ns);
        rt::scoped!(
            Maybe<unique_ptr<Instant, default_delete<Instant>>>,
            t_2 = extract_rust_result_unique_ptr::<Instant>(isolate, t.live())
        );
        !t_2.move_to(instant.p())
    } {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zdt = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
    if {
        rt::temp!(t, ResultZonedDateTime);
        instant.to_zoned_date_time_iso_with_provider(t.p(), time_zone, time_zone_provider());
        rt::scoped!(
            Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
            t_2 = extract_rust_result_unique_ptr::<ZonedDateTime>(isolate, t.live())
        );
        !t_2.move_to(zdt.p())
    } {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    just_2(zdt.p())
}

// ====== Construction operations ======

/// Implementing val.toFoo() for different Temporal types Foo
/// (this is distinct from the ToTemporalFoo abstract operations below)
pub unsafe fn generic_to_temporal_method<DstType: Copy, T: Copy>(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainDate>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<DstType>
where
    optional::optional<
        unique_ptr<T, default_delete<T>>,
        __optional_move_base<
            unique_ptr<T, default_delete<T>>,
            __optional_destruct_base<unique_ptr<T, default_delete<T>>>,
        >,
    >: rt::Destroy,
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    Maybe<unique_ptr<T, default_delete<T>>>: rt::Destroy,
    result<unique_ptr<T, default_delete<T>>, TemporalError>: rt::Destroy,
    DstType: GetConstructorTarget,
    T: OperatorDelete,
    Ptr<Isolate>: ConstructRustWrappingType<T, DstType>,
{
    rt::scoped!(CppGCManagedPtr<PlainDate>, t = val.wrapped_rust());
    let object = t.raw();
    rt::temp!(t_2, result<unique_ptr<T, default_delete<T>>, TemporalError>);
    method.get::<unsafe fn(*mut result<unique_ptr<T, default_delete<T>>, TemporalError>, *mut PlainDate), _>(object)(
        t_2.p().raw(),
        method.adjust(object).raw(),
    );
    construct_rust_wrapping_type_result::<_, T>(isolate, t_2.live())
}

/// Same as above, but for infallible conversions
pub unsafe fn generic_to_temporal_method_val<DstType: Copy, T: Copy>(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalZonedDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<DstType>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    DstType: GetConstructorTarget,
    Ptr<Isolate>: ConstructRustWrappingType<T, DstType>,
{
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, t = val.wrapped_rust());
    let object = t.raw();
    rt::scoped!(unique_ptr<T, default_delete<T>>, t_2 = method.get::<unsafe fn(*mut ZonedDateTime) -> unique_ptr<T, default_delete<T>>, _>(object)(method.adjust(object).raw()));
    construct_rust_wrapping_type(isolate, t_2.p())
}

pub unsafe fn generic_to_temporal_method_val_js_temporal_plain_date_time<DstType: Copy, T: Copy>(
    isolate: Ptr<Isolate>,
    val: DirectHandle<JSTemporalPlainDateTime>,
    method: rt::MemberFn,
) -> MaybeDirectHandle<DstType>
where
    unique_ptr<T, default_delete<T>>: rt::Destroy,
    DstType: GetConstructorTarget,
    Ptr<Isolate>: ConstructRustWrappingType<T, DstType>,
{
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, t = val.wrapped_rust());
    let object = t.raw();
    rt::scoped!(unique_ptr<T, default_delete<T>>, t_2 = method.get::<unsafe fn(*mut PlainDateTime) -> unique_ptr<T, default_delete<T>>, _>(object)(method.adjust(object).raw()));
    construct_rust_wrapping_type(isolate, t_2.p())
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
///
/// We split this out since Temporal is lazy-initialized; so we do not wish
/// to call ConstructRustWrappingType in a context where Temporal has not yet
/// been initialized (e.g. DurationFormat)
pub unsafe fn to_temporal_duration_rust(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> Maybe<unique_ptr<Duration, default_delete<Duration>>> {
    // 1. If item is an Object and item has an [[InitializedTemporalDuration]]
    // internal slot, then a. a. Return ! CreateTemporalDuration(item.[[Years]],
    // item.[[Months]], item.[[Weeks]], item.[[Days]], item.[[Hours]],
    // item.[[Minutes]], item.[[Seconds]], item.[[Milliseconds]],
    // item.[[Microseconds]], item.[[Nanoseconds]]).
    if is_js_temporal_duration(item.deref_object()) {
        let duration = cast::<JSTemporalDuration, Object, _, DirectHandle<JSTemporalDuration>>(item);
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return just_2(Ptr::to(
            &mut rt::scoped((*Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut()).clone()).0,
        ));
    }
    // 2. If item is not an Object, then
    if !is_js_receiver(item.deref_object()) {
        // a. If item is not a String, throw a TypeError exception.
        if !is_string(item.deref_object()) {
            isolate.throw(
                TaggedObject::from_tagged_impl(
                    isolate
                        .factory()
                        .new_type_error_with_args_string_handle(
                            MessageTemplate::Temporal,
                            isolate.factory().new_string_from_static_chars::<46>(
                                Ptr::new(rt::literal(b"Duration argument must be Duration or string.\0")),
                                AllocationType::Young,
                            ),
                        )
                        .deref()
                        .base
                        .base,
                ),
                Ptr::null(),
                false,
            );
            return Maybe::<unique_ptr<Duration, default_delete<Duration>>>::from_null_maybe_type_null_maybe_type_2(
                NULL_MAYBE,
            );
        }
        let str_ = cast::<String, Object, _, DirectHandle<String>>(item);
        // b. Let result be ? ParseTemporalDurationString(string).
        rt::object!(ResultDuration, mut rust_result = handle_string_encodings::<unique_ptr<Duration, default_delete<Duration>>>(isolate, str_, Ptr::to(&mut rt::scoped::<function_5<*mut ResultDuration, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultDuration>, view: *mut string_view| {
            let view = *view;
            Duration::from_utf8(ret, view);
        })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultDuration, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultDuration>, view: *mut u16string_view| {
            let view = *view;
            Duration::from_utf16(ret, view);
        })).0)));
        return extract_rust_result_unique_ptr(isolate, rust_result.p());
    }
    rt::local!(partial = PartialDuration::construct());
    if !to_temporal_partial_duration_record(isolate, item).to_ptr(partial) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::<unique_ptr<Duration, default_delete<Duration>>>::from_null_maybe_type_null_maybe_type_2(
            NULL_MAYBE,
        );
    }
    rt::object!(ResultDuration, t = Duration::from_partial_duration(*partial));
    extract_rust_result_unique_ptr(isolate, t)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
pub unsafe fn to_temporal_duration(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    rt::scoped!(unique_ptr<Duration, default_delete<Duration>>, duration = unique_ptr::<Duration, default_delete<Duration>>::new());
    move_return_on_exception!(duration.p(), to_temporal_duration_rust(isolate, item, method_name));
    construct_rust_wrapping_type(isolate, duration.p())
}

/// Used in DurationFormat
/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalduration
///
/// Used by DurationFormat
pub unsafe fn to_temporal_duration_as_record(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> Maybe<DurationRecord> {
    rt::scoped!(unique_ptr<Duration, default_delete<Duration>>, duration = unique_ptr::<Duration, default_delete<Duration>>::new());
    if !Ptr::to(&mut rt::scoped(to_temporal_duration_rust(isolate, item, method_name)).0).move_to(duration.p()) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type_null_maybe_type(NULL_MAYBE);
    }
    just_4(Ptr::to(&mut DurationRecord {
        years: duration.years() as f64,
        months: duration.months() as f64,
        weeks: duration.weeks() as f64,
        time_duration: TimeDurationRecord {
            days: duration.days() as f64,
            hours: duration.hours() as f64,
            minutes: duration.minutes() as f64,
            seconds: duration.seconds() as f64,
            milliseconds: duration.milliseconds() as f64,
            microseconds: duration.microseconds(),
            nanoseconds: duration.nanoseconds(),
        },
    }))
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalinstant
pub unsafe fn to_temporal_instant(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    // 1. If item is an Object, then
    // a. If item has an [[InitializedTemporalInstant]] or
    //    [[InitializedTemporalZonedDateTime]] internal slot, then
    if is_js_temporal_instant(item.deref_object()) {
        let instant = cast::<JSTemporalInstant, Object, _, DirectHandle<JSTemporalInstant>>(item);
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return construct_rust_wrapping_type(
            isolate,
            Ptr::to(&mut rt::scoped((*Ptr::to(&mut rt::scoped(instant.wrapped_rust()).0).arrow_mut()).clone()).0),
        );
    } else if heap_object::is_js_temporal_zoned_date_time(item.deref_object()) {
        let zdt = cast::<JSTemporalZonedDateTime, Object, _, DirectHandle<JSTemporalZonedDateTime>>(item);
        let ns = Ptr::to(&mut rt::scoped(zdt.wrapped_rust()).0).arrow_mut().epoch_nanoseconds();
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        rt::object!(ResultInstant, t = Instant::try_new(ns));
        return construct_rust_wrapping_type_result(isolate, t);
    }
    // c. Set item to ?ToPrimitive(item, STRING).
    let mut item_prim = DirectHandle::<Object, Handle<Object>>::new();
    if is_js_receiver(item.deref_object()) {
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(
            item_prim.p(),
            JSReceiver::to_primitive_direct_handle(
                isolate,
                cast::<JSReceiver, Object, _, _>(item),
                ToPrimitiveHint::String
            )
        );
    } else {
        item_prim = item;
    }
    if !is_string(item_prim.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<44>(
                    Ptr::new(rt::literal(b"Instant argument must be Instant or string.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let item_string = cast::<String, Object, _, DirectHandle<String>>(item_prim);
    rt::object!(ResultInstant, mut rust_result = handle_string_encodings::<unique_ptr<Instant, default_delete<Instant>>>(isolate, item_string, Ptr::to(&mut rt::scoped::<function_5<*mut ResultInstant, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultInstant>, view: *mut string_view| {
        let view = *view;
        Instant::from_utf8(ret, view);
    })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultInstant, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultInstant>, view: *mut u16string_view| {
        let view = *view;
        Instant::from_utf16(ret, view);
    })).0)));
    construct_rust_wrapping_type_result(isolate, rust_result.p())
}

// A lot of branches in the ToTemporalFoo functions read the overflow object and
// do nothing with it
macro_rules! read_and_discard_overflow {
    ($options_obj:expr, $isolate:expr, $method_name:expr) => {
        if crate::src::objects::js_temporal_objects::to_temporal_overflow_handle_undefined(
            $isolate,
            $options_obj,
            $method_name,
        )
        .is_empty()
        {
            // DCHECK((isolate)->has_exception());
            return crate::src::handles::maybe_handles::MaybeDirectHandle::from_null_maybe_type(
                crate::include::v8_maybe::NULL_MAYBE,
            );
        }
    };
}
pub(crate) use read_and_discard_overflow;

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaltime
pub unsafe fn to_temporal_time(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<44>(
                    Ptr::new(rt::literal(b"Time-like argument must be object or string\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type =
        casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).map().instance_type();
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        let mut partial = *NULL_PARTIAL_TIME.p();
        // a. If item has an [[InitializedTemporalTime]] internal slot, then
        if is_js_temporal_plain_time(instance_type) {
            let cast = casting::cast::<JSTemporalPlainTime, Object, _, DirectHandle<JSTemporalPlainTime>>(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            read_and_discard_overflow!(options_obj, isolate, method_name);
            // iii. Return !CreateTemporalTime(item.[[Time]]).
            return construct_rust_wrapping_type(
                isolate,
                Ptr::to(&mut rt::scoped((*Ptr::to(&mut rt::scoped(cast.wrapped_rust()).0).arrow_mut()).clone()).0),
            );
        } else if is_js_temporal_plain_date_time(instance_type) {
            // iii. Return ! CreateTemporalTime(item.[[ISODateTime]].[[Time]]).
            partial =
                get_partial_time_js_temporal_plain_date_time(casting::cast::<JSTemporalPlainDateTime, Object, _, _>(
                    item,
                ));
            // c. If item has an [[InitializedTemporalZonedDateTime]] internal slot,
            // then
        } else if is_js_temporal_zoned_date_time(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[epoch_nanoseconds]]).
            partial =
                get_partial_time_js_temporal_zoned_date_time(casting::cast::<JSTemporalZonedDateTime, Object, _, _>(
                    item,
                ));
            // iv. Return !CreateTemporalTime(isoDateTime.[[Time]]).
        } else {
            // d. Let result be ?ToTemporalTimeRecord(item).
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            let mut record = TimeRecord::new();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_4!(
                record.p(),
                to_temporal_time_record(isolate, item_recvr, method_name, Completeness::Complete)
            );
            // e. Let resolvedOptions be ? GetOptionsObject(options).
            // f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            let mut overflow = ArithmeticOverflow::new();
            assign_return_on_exception!(
                overflow.p(),
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            // g. Set result to ? RegulateTime(result.[[Hour]], result.[[Minute]],
            // result.[[Second]], result.[[Millisecond]], result.[[Microsecond]],
            // result.[[Nanosecond]], overflow).
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_4!(partial.p(), record.regulate(isolate, overflow));
            rt::object!(ResultPlainTime, t = PlainTime::from_partial(partial, optional_3::from_value_2(overflow)));
            return construct_rust_wrapping_type_result(isolate, t);
        }
        // (found in each branch above)
        let mut overflow = ArithmeticOverflow::new();
        // e. Let resolvedOptions be ?GetOptionsObject(options).
        // f. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        assign_return_on_exception!(
            overflow.p(),
            to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
        );
        rt::object!(ResultPlainTime, t = PlainTime::from_partial(partial, optional_3::from_value_2(overflow)));
        construct_rust_wrapping_type_result::<JSTemporalPlainTime, _>(isolate, t)
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<44>(
                        Ptr::new(rt::literal(b"Time-like argument must be object or string\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        rt::object!(ResultPlainTime, mut rust_result = handle_string_encodings::<unique_ptr<PlainTime, default_delete<PlainTime>>>(isolate, str_, Ptr::to(&mut rt::scoped::<function_5<*mut ResultPlainTime, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultPlainTime>, view: *mut string_view| {
            let view = *view;
            PlainTime::from_utf8(ret, view);
        })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultPlainTime, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultPlainTime>, view: *mut u16string_view| {
            let view = *view;
            PlainTime::from_utf16(ret, view);
        })).0)));
        rt::scoped!(unique_ptr<PlainTime, default_delete<PlainTime>>, time = unique_ptr::<PlainTime, default_delete<PlainTime>>::new());
        move_return_on_exception!(time.p(), extract_rust_result_unique_ptr(isolate, rust_result.p()));
        read_and_discard_overflow!(options_obj, isolate, method_name);
        construct_rust_wrapping_type::<JSTemporalPlainTime, _>(isolate, time.p())
    }
}

/// Instead of returning Midnight, just returns null, since temporal_rs
/// handles the midnight-setting
///
/// https://tc39.es/proposal-temporal/#sec-temporal-totimerecordormidnight
pub unsafe fn to_time_record_or_midnight(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    output_time: Ptr<DirectHandle<JSTemporalPlainTime>>,
    method_name: Ptr<i8>,
) -> Maybe<CppGCManagedPtr<PlainTime>> {
    // 1. If item is undefined, return MidnightTimeRecord().
    if is_undefined_object(item.deref_object()) {
        return just_2(Ptr::to(&mut rt::scoped(CppGCManagedPtr::<PlainTime>::new()).0));
    }
    // 2. Let plainTime be ? ToTemporalTime(item).
    if !to_temporal_time(isolate, item, MaybeDirectHandle::new(), method_name).to(output_time) {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 3. Return plainTime.[[Time]].
    rt::scoped!(CppGCManagedPtr<PlainTime>, empty = output_time.wrapped_rust());
    just_2(empty.p())
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldate
pub unsafe fn to_temporal_date(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3a; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<40>(
                    Ptr::new(rt::literal(b"Date argument must be object or string.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type =
        casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).map().instance_type();
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        let mut partial = *NULL_PARTIAL_DATE.p();
        // a. If item has an [[InitializedTemporalDate]] internal slot, then
        if is_js_temporal_plain_date(instance_type) {
            let cast = casting::cast::<JSTemporalPlainDate, Object, _, DirectHandle<JSTemporalPlainDate>>(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            read_and_discard_overflow!(options_obj, isolate, method_name);
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return construct_rust_wrapping_type(
                isolate,
                Ptr::to(&mut rt::scoped((*Ptr::to(&mut rt::scoped(cast.wrapped_rust()).0).arrow_mut()).clone()).0),
            );
        } else if is_js_temporal_zoned_date_time(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[epoch_nanoseconds]]).
            //
            // iv. Return !CreateTemporalDate(isoDateTime.[[ISODate]],
            // item.[[Calendar]]).
            partial =
                get_partial_date_js_temporal_zoned_date_time(casting::cast::<JSTemporalZonedDateTime, Object, _, _>(
                    item,
                ));
            // c. If item has an [[InitializedTemporalDateTime]] internal slot, then
        } else if is_js_temporal_plain_date_time(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial =
                get_partial_date_js_temporal_plain_date_time(casting::cast::<JSTemporalPlainDateTime, Object, _, _>(
                    item,
                ));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            assign_return_on_exception!(
                kind.p(),
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::object!(
                    Maybe<CombinedRecord>,
                    t = prepare_calendar_fields(isolate, kind, item_recvr, ALL_DATE_FLAGS, RequiredFields::None)
                );
                !t.move_to(fields)
            } {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut overflow = ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            assign_return_on_exception!(
                overflow.p(),
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            if !fields.regulate(isolate, overflow).to_partial_date(partial.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            rt::object!(ResultPlainDate, t = PlainDate::from_partial(partial, optional_3::from_value_2(overflow)));
            return construct_rust_wrapping_type_result(isolate, t);
        }
        // (from each branch above)
        // i. Let resolvedOptions be ? GetOptionsObject(options).
        // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        rt::object!(
            ResultPlainDate,
            t = PlainDate::from_partial(partial, optional_3::<ArithmeticOverflow>::from_nullopt_t(NULLOPT))
        );
        construct_rust_wrapping_type_result::<JSTemporalPlainDate, _>(isolate, t)
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<40>(
                        Ptr::new(rt::literal(b"Date argument must be object or string.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust.

        rt::scoped!(unique_ptr<ParsedDate, default_delete<ParsedDate>>, date = unique_ptr::<ParsedDate, default_delete<ParsedDate>>::new());
        rt::object!(ResultParsedDate, mut rust_result = handle_string_encodings::<unique_ptr<ParsedDate, default_delete<ParsedDate>>>(isolate, str_, Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDate, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultParsedDate>, view: *mut string_view| {
            let view = *view;
            ParsedDate::from_utf8(ret, view);
        })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDate, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultParsedDate>, view: *mut u16string_view| {
            let view = *view;
            ParsedDate::from_utf16(ret, view);
        })).0)));
        move_return_on_exception!(date.p(), extract_rust_result_unique_ptr(isolate, rust_result.p()));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        rt::object!(ResultPlainDate, t = PlainDate::from_parsed(date.deref()));
        construct_rust_wrapping_type_result::<JSTemporalPlainDate, _>(isolate, t)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporaldatetime
pub unsafe fn to_temporal_date_time(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<44>(
                    Ptr::new(rt::literal(b"DateTime argument must be object or string.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type =
        casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).map().instance_type();
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        let mut partial = *NULL_PARTIAL_DATE_TIME.p();
        // a. If item has an [[InitializedTemporalDateTime]] internal slot, then
        if is_js_temporal_plain_date_time(instance_type) {
            let cast = casting::cast::<JSTemporalPlainDateTime, Object, _, DirectHandle<JSTemporalPlainDateTime>>(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            read_and_discard_overflow!(options_obj, isolate, method_name);
            // iii. Return !CreateTemporalDate(item.[[Date]], item.[[Calendar]]).
            return construct_rust_wrapping_type(
                isolate,
                Ptr::to(&mut rt::scoped((*Ptr::to(&mut rt::scoped(cast.wrapped_rust()).0).arrow_mut()).clone()).0),
            );
        } else if is_js_temporal_zoned_date_time(instance_type) {
            // i. Let isoDateTime be GetISODateTimeFor(item.[[TimeZone]],
            // item.[[epoch_nanoseconds]]).
            //
            // iv. Return !CreateTemporalDateTime(isoDateTime, item.[[Calendar]]).
            partial =
                get_partial_date_time_js_temporal_zoned_date_time(
                    casting::cast::<JSTemporalZonedDateTime, Object, _, _>(item),
                );
            // c. If item has an [[InitializedTemporalDate]] internal slot, then
        } else if is_js_temporal_plain_date(instance_type) {
            // iii. Return !CreateTemporalDate(item.[[ISODateTime]].[[ISODate]],
            // item.[[Calendar]]).
            partial = get_partial_date_time(casting::cast::<JSTemporalPlainDate, Object, _, _>(item));
        } else {
            // d. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            assign_return_on_exception!(
                kind.p(),
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», « hour, minute, second, millisecond, microsecond,
            // nanosecond», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::object!(
                    Maybe<CombinedRecord>,
                    t = prepare_calendar_fields(
                        isolate,
                        kind,
                        item_recvr,
                        flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                        RequiredFields::None
                    )
                );
                !t.move_to(fields)
            } {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut overflow = ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            assign_return_on_exception!(
                overflow.p(),
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            if !fields.regulate_partial_date_time(isolate, overflow).to_partial_date_time(partial.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            rt::object!(
                ResultPlainDateTime,
                t = PlainDateTime::from_partial(partial, optional_3::from_value_2(overflow))
            );
            return construct_rust_wrapping_type_result(isolate, t);
        }
        let mut overflow = ArithmeticOverflow::new();
        // f. Let resolvedOptions be ?GetOptionsObject(options).
        // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        assign_return_on_exception!(
            overflow.p(),
            to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
        );
        rt::object!(ResultPlainDateTime, t = PlainDateTime::from_partial(partial, optional_3::from_value_2(overflow)));
        construct_rust_wrapping_type_result::<JSTemporalPlainDateTime, _>(isolate, t)
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<44>(
                        Ptr::new(rt::literal(b"DateTime argument must be object or string.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>, date = unique_ptr::<ParsedDateTime, default_delete<ParsedDateTime>>::new());
        rt::object!(ResultParsedDateTime, mut rust_result = handle_string_encodings::<unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>>(isolate, str_, Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDateTime, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultParsedDateTime>, view: *mut string_view| {
            let view = *view;
            ParsedDateTime::from_utf8(ret, view);
        })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDateTime, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultParsedDateTime>, view: *mut u16string_view| {
            let view = *view;
            ParsedDateTime::from_utf16(ret, view);
        })).0)));
        move_return_on_exception!(date.p(), extract_rust_result_unique_ptr(isolate, rust_result.p()));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        rt::object!(ResultPlainDateTime, t = PlainDateTime::from_parsed(date.deref()));
        construct_rust_wrapping_type_result::<JSTemporalPlainDateTime, _>(isolate, t)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalyearmonth
pub unsafe fn to_temporal_year_month(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<45>(
                    Ptr::new(rt::literal(b"YearMonth argument must be object or string.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type =
        casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).map().instance_type();
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If item has an [[InitializedTemporalYearMonth]] internal slot, then
        if is_js_temporal_plain_year_month(instance_type) {
            let cast =
                casting::cast::<JSTemporalPlainYearMonth, Object, _, DirectHandle<JSTemporalPlainYearMonth>>(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            read_and_discard_overflow!(options_obj, isolate, method_name);
            // iii. Return ! CreateTemporalYearMonth(item.[[ISODate]],
            // item.[[Calendar]]).
            construct_rust_wrapping_type::<JSTemporalPlainYearMonth, _>(
                isolate,
                Ptr::to(&mut rt::scoped((*Ptr::to(&mut rt::scoped(cast.wrapped_rust()).0).arrow_mut()).clone()).0),
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            let mut kind = AnyCalendarKind::new();
            assign_return_on_exception!(
                kind.p(),
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code», «», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::object!(
                    Maybe<CombinedRecord>,
                    t = prepare_calendar_fields(
                        isolate,
                        kind,
                        item_recvr,
                        bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
                        RequiredFields::None
                    )
                );
                !t.move_to(fields)
            } {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = ArithmeticOverflow::new();
            assign_return_on_exception!(
                overflow.p(),
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            let mut partial = *NULL_PARTIAL_DATE.p();
            if !fields.regulate(isolate, overflow).to_partial_date(partial.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // f. Let isoDate be ? CalendarYearMonthFromFields(calendar, fields,
            // overflow).
            //
            // g. Return !CreateTemporalYearMonth(isoDate, calendar).
            rt::object!(
                ResultPlainYearMonth,
                t = PlainYearMonth::from_partial(partial, optional_3::from_value_2(overflow))
            );
            construct_rust_wrapping_type_result::<JSTemporalPlainYearMonth, _>(isolate, t)
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<45>(
                        Ptr::new(rt::literal(b"YearMonth argument must be object or string.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(unique_ptr<ParsedDate, default_delete<ParsedDate>>, date = unique_ptr::<ParsedDate, default_delete<ParsedDate>>::new());
        rt::object!(ResultParsedDate, mut rust_result = handle_string_encodings::<unique_ptr<ParsedDate, default_delete<ParsedDate>>>(isolate, str_, Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDate, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultParsedDate>, view: *mut string_view| {
            let view = *view;
            ParsedDate::year_month_from_utf8(ret, view);
        })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDate, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultParsedDate>, view: *mut u16string_view| {
            let view = *view;
            ParsedDate::year_month_from_utf16(ret, view);
        })).0)));
        move_return_on_exception!(date.p(), extract_rust_result_unique_ptr(isolate, rust_result.p()));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        rt::object!(ResultPlainYearMonth, t = PlainYearMonth::from_parsed(date.deref()));
        construct_rust_wrapping_type_result::<JSTemporalPlainYearMonth, _>(isolate, t)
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

rt::forward!(ZDTOptions as v8_maybe::New: new() -> Self = Self::new);

pub unsafe fn get_zdt_options(
    isolate: Ptr<Isolate>,
    maybe_options_obj: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> Maybe<ZDTOptions> {
    let mut options = ZDTOptions {
        disambiguation: Disambiguation::from_disambiguation_value(Disambiguation::COMPATIBLE),
        offset_option: OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::REJECT),
        overflow: ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN),
    };
    let mut options_obj = DirectHandle::<Object, Handle<Object>>::new();
    if !maybe_options_obj.to_handle_direct_handle_ptr(options_obj.p()) {
        return just_copy(options);
    }
    // (to_temporal_zoned_date_time) g. Let resolvedOptions be
    // ?get_options_object(options).
    //
    // (to_temporal_zoned_date_time) h. Let disambiguation be
    // ?GetTemporalDisambiguationOption(resolvedOptions).
    if !get_temporal_disambiguation_option_handle_undefined(isolate, options_obj, method_name)
        .to(options.disambiguation.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // (to_temporal_zoned_date_time) i. Let offsetOption be
    // ?GetTemporalOffsetOption(resolvedOptions, reject).
    if !get_temporal_offset_option_handle_undefined(
        isolate,
        options_obj,
        OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::REJECT),
        method_name,
    )
    .to(options.offset_option.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // (to_temporal_zoned_date_time) ii. Perform
    // ?GetTemporalOverflowOption(resolvedOptions).
    if !to_temporal_overflow_handle_undefined(
        isolate,
        MaybeDirectHandle::from_direct_handle_2(options_obj),
        method_name,
    )
    .to(options.overflow.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    just_copy(options)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalzoneddatetime
/// Note this skips the options-parsing steps and instead asks the caller to pass
/// it in
pub unsafe fn to_temporal_zoned_date_time(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<49>(
                    Ptr::new(rt::literal(b"ZonedDateTime argument must be object or string.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type =
        casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).map().instance_type();
    // 2. Let offsetBehaviour be option.
    // 3. Let matchBehaviour be match-exactly.
    // (handled in Rust)

    // 4. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If item has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if is_js_temporal_zoned_date_time(instance_type) {
            let cast = casting::cast::<JSTemporalZonedDateTime, Object, _, DirectHandle<JSTemporalZonedDateTime>>(item);
            // iii. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // iv. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // v. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            assign_return_on_exception!(options.p(), get_zdt_options(isolate, options_obj, method_name));
            // vi. Return !CreateTemporalZonedDateTime(item.[[EpochNanoseconds]],
            // item.[[TimeZone]], item.[[Calendar]]).
            construct_rust_wrapping_type::<JSTemporalZonedDateTime, _>(
                isolate,
                Ptr::to(&mut rt::scoped((*Ptr::to(&mut rt::scoped(cast.wrapped_rust()).0).arrow_mut()).clone()).0),
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            assign_return_on_exception!(
                kind.p(),
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
            // c. Let fields be ? PrepareCalendarFields(calendar, item, « year,
            // month, month-code, day», « hour, minute, second, millisecond,
            // microsecond, nanosecond, offset, time-zone», « time-zone»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::object!(
                    Maybe<CombinedRecord>,
                    t = prepare_calendar_fields(
                        isolate,
                        kind,
                        item_recvr,
                        flags::bitor(
                            flags::bitor(
                                flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                                calendar_fields_flag::OFFSET
                            ),
                            calendar_fields_flag::TIME_ZONE
                        ),
                        RequiredFields::TimeZone
                    )
                );
                !t.move_to(fields)
            } {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // h. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // i. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // j. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            assign_return_on_exception!(options.p(), get_zdt_options(isolate, options_obj, method_name));
            let mut partial = *NULL_PARTIAL_ZONED_DATE_TIME.p();
            // DCHECK((isolate)->has_exception());
            assign_return_on_exception_4!(
                partial.p(),
                fields.regulate_partial_zoned_date_time(isolate, options.overflow)
            );
            rt::object!(
                ResultZonedDateTime,
                t = ZonedDateTime::from_partial_with_provider(
                    partial,
                    optional_3::from_value_2(options.overflow),
                    optional_3::from_value_2(options.disambiguation),
                    optional_3::from_value_2(options.offset_option),
                    time_zone_provider()
                )
            );
            construct_rust_wrapping_type_result::<JSTemporalZonedDateTime, _>(isolate, t)
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<49>(
                        Ptr::new(rt::literal(b"ZonedDateTime argument must be object or string.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // b. Let result be ? ParseISODateTime(item, «
        // TemporalDateTimeString[+Zoned] »).
        //
        // Steps b-l handled in Rust
        rt::scoped!(unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>, parsed = unique_ptr::<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>::new());
        rt::object!(ResultParsedZonedDateTime, mut rust_result = handle_string_encodings::<unique_ptr<ParsedZonedDateTime, default_delete<ParsedZonedDateTime>>>(isolate, str_, Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedZonedDateTime, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultParsedZonedDateTime>, view: *mut string_view| {
            let view = *view;
            ParsedZonedDateTime::from_utf8_with_provider(ret, view, time_zone_provider());
        })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedZonedDateTime, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultParsedZonedDateTime>, view: *mut u16string_view| {
            let view = *view;
            ParsedZonedDateTime::from_utf16_with_provider(ret, view, time_zone_provider());
        })).0)));
        move_return_on_exception!(parsed.p(), extract_rust_result_unique_ptr(isolate, rust_result.p()));
        // o. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
        // p. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
        // q. Perform ? GetTemporalOverflowOption(resolvedOptions).
        let mut options = ZDTOptions::new();
        assign_return_on_exception!(options.p(), get_zdt_options(isolate, options_obj, method_name));
        // Rest of the steps handled in Rust
        rt::object!(
            ResultZonedDateTime,
            t = ZonedDateTime::from_parsed_with_provider(
                parsed.deref(),
                options.disambiguation,
                options.offset_option,
                time_zone_provider()
            )
        );
        construct_rust_wrapping_type_result::<JSTemporalZonedDateTime, _>(isolate, t)
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-totemporalmonthday
pub unsafe fn to_temporal_month_day(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    options_obj: MaybeDirectHandle<Object>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // 1. If options is not present, set options to undefined.
    // (handled by caller)

    // This error is eventually thrown by step 3; we perform a check early
    // so that we can optimize with InstanceType. Step 1 and 2 are unobservable.
    if !is_heap_object(item.deref_object()) {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<44>(
                    Ptr::new(rt::literal(b"MonthDay argument must be object or string.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type =
        casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).map().instance_type();
    // 2. If item is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If item has an [[InitializedTemporalMonthDay]] internal slot, then
        if is_js_temporal_plain_month_day(instance_type) {
            let cast = casting::cast::<JSTemporalPlainMonthDay, Object, _, DirectHandle<JSTemporalPlainMonthDay>>(item);
            // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
            read_and_discard_overflow!(options_obj, isolate, method_name);
            // iii. Return ! CreateTemporalMonthDay(item.[[ISODate]],
            // item.[[Calendar]]).
            construct_rust_wrapping_type::<JSTemporalPlainMonthDay, _>(
                isolate,
                Ptr::to(&mut rt::scoped((*Ptr::to(&mut rt::scoped(cast.wrapped_rust()).0).arrow_mut()).clone()).0),
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            let mut kind = AnyCalendarKind::new();
            assign_return_on_exception!(
                kind.p(),
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
            // c. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::object!(
                    Maybe<CombinedRecord>,
                    t = prepare_calendar_fields(
                        isolate,
                        kind,
                        item_recvr,
                        flags::bitor(
                            bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
                            calendar_fields_flag::DAY
                        ),
                        RequiredFields::None
                    )
                );
                !t.move_to(fields)
            } {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // Remaining steps handled in Rust

            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = ArithmeticOverflow::new();
            assign_return_on_exception!(
                overflow.p(),
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            // f. Let isoDate be ? CalendarMonthDayFromFields(calendar, fields,
            //    overflow).
            //
            // g. Return ! CreateTemporalMonthDay(isoDate, calendar).
            let mut partial = *NULL_PARTIAL_DATE.p();
            if !fields.regulate(isolate, overflow).to_partial_date(partial.p()) {
                rt::dcheck!(isolate.has_exception());
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            rt::object!(
                ResultPlainMonthDay,
                t = PlainMonthDay::from_partial(partial, optional_3::from_value_2(overflow))
            );
            construct_rust_wrapping_type_result::<JSTemporalPlainMonthDay, _>(isolate, t)
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<44>(
                        Ptr::new(rt::literal(b"MonthDay argument must be object or string.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(unique_ptr<ParsedDate, default_delete<ParsedDate>>, date = unique_ptr::<ParsedDate, default_delete<ParsedDate>>::new());
        rt::object!(ResultParsedDate, mut rust_result = handle_string_encodings::<unique_ptr<ParsedDate, default_delete<ParsedDate>>>(isolate, str_, Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDate, *const __policy_storage, *mut string_view>>(rt::function!(|ret: Ptr<ResultParsedDate>, view: *mut string_view| {
            let view = *view;
            ParsedDate::month_day_from_utf8(ret, view);
        })).0), Ptr::to(&mut rt::scoped::<function_5<*mut ResultParsedDate, *const __policy_storage, *mut u16string_view>>(rt::function!(|ret: Ptr<ResultParsedDate>, view: *mut u16string_view| {
            let view = *view;
            ParsedDate::month_day_from_utf16(ret, view);
        })).0)));
        move_return_on_exception!(date.p(), extract_rust_result_unique_ptr(isolate, rust_result.p()));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        rt::object!(ResultPlainMonthDay, t = PlainMonthDay::from_parsed(date.deref()));
        construct_rust_wrapping_type_result::<JSTemporalPlainMonthDay, _>(isolate, t)
    }
}

pub unsafe fn to_temporal_generic(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainTime> {
    to_temporal_time(isolate, item, MaybeDirectHandle::new(), method_name)
}

pub unsafe fn to_temporal_generic_js_temporal_plain_date(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    to_temporal_date(isolate, item, MaybeDirectHandle::new(), method_name)
}

pub unsafe fn to_temporal_generic_js_temporal_plain_date_time(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    to_temporal_date_time(isolate, item, MaybeDirectHandle::new(), method_name)
}

pub unsafe fn to_temporal_generic_js_temporal_plain_year_month(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    to_temporal_year_month(isolate, item, MaybeDirectHandle::new(), method_name)
}

pub unsafe fn to_temporal_generic_js_temporal_plain_month_day(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    to_temporal_month_day(isolate, item, MaybeDirectHandle::new(), method_name)
}

/// These two have a different number of arguments
pub unsafe fn to_temporal_generic_js_temporal_instant(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    to_temporal_instant(isolate, item, method_name)
}

pub unsafe fn to_temporal_generic_js_temporal_zoned_date_time(
    isolate: Ptr<Isolate>,
    item: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    to_temporal_zoned_date_time(isolate, item, MaybeDirectHandle::new(), method_name)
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
    pub date: shared_ptr<PlainDate>,
    pub zoned: shared_ptr<ZonedDateTime>,
}

impl RelativeTo {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { date: shared_ptr::new_move(other.date.p()), zoned: shared_ptr::new_move(other.zoned.p()) }
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.date.assign_move(other.date.p());
        self.zoned.assign_move(other.zoned.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.zoned.destroy();
        self.date.destroy();
    }
}

rt::forward!(RelativeTo as NewWithZone<Ptr<RelativeTo>, false, (), (), (), false>: new(other: Ptr<RelativeTo>) -> Self = Self::new_move);

impl RelativeTo {
    #[inline]
    pub unsafe fn new() -> Self { Self { date: shared_ptr::new(), zoned: shared_ptr::new() } }

    #[inline]
    pub unsafe fn with_val(mut val: shared_ptr<PlainDate>) -> Self {
        let _val = rt::guard(val.p());
        Self { date: shared_ptr::new_move(val.p()), zoned: shared_ptr::new() }
    }

    #[inline]
    pub unsafe fn with_val_zoned_date_time(mut val: shared_ptr<ZonedDateTime>) -> Self {
        let _val = rt::guard(val.p());
        Self { date: shared_ptr::new(), zoned: shared_ptr::new_move(val.p()) }
    }

    #[inline]
    pub unsafe fn with_owned(owned: Ptr<OwnedRelativeTo>) -> Self {
        let this = Self { date: shared_ptr::new(), zoned: shared_ptr::new() };
        this.date.assign_unique_ptr::<default_delete<PlainDate>, _>(owned.date.p());
        this.zoned.assign_unique_ptr::<default_delete<ZonedDateTime>, _>(owned.zoned.p());
        this
    }

    #[inline]
    pub unsafe fn to_rust(&self) -> crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::RelativeTo{
        crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::RelativeTo::RelativeTo { date: self.date.get(), zoned: self.zoned.get() }
    }
}

impl rt::Destroy for RelativeTo {
    #[inline(always)]
    unsafe fn destroy(this: *mut RelativeTo) { RelativeTo::destroy(&*this) }
}

rt::forward!(RelativeTo as v8_maybe::New: new() -> Self = Self::new);

/// https://tc39.es/proposal-temporal/#sec-temporal-gettemporalrelativetooption
/// Also handles the undefined case from get_options_object
pub unsafe fn get_temporal_relative_to_option_handle_undefined(
    isolate: Ptr<Isolate>,
    options: DirectHandle<Object, Handle<Object>>,
) -> Maybe<RelativeTo> {
    let _ret_ = rt::scoped(RelativeTo::new());
    // Default is empty
    if is_undefined_object(options.deref_object()) {
        return just_2(Ptr::to(&mut rt::scoped(RelativeTo::new()).0));
    }
    let relativeto_ident = isolate.factory().relative_to_string();
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        throw_new_error_2!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::TemporalWithArg,
                isolate.factory().new_string_from_static_chars::<23>(OPTION_MUST_BE_OBJECT.p(), AllocationType::Young),
                relativeto_ident
            )
        );
    }
    // 1. Let value be ?Get(options, "relativeTo").
    let mut value = DirectHandle::<Object, Handle<Object>>::new();
    if !JSReceiver::get_property(
        isolate,
        cast::<JSReceiver, Object, _, _>(options),
        DirectHandle::from_handle_internalized_string(relativeto_ident),
    )
    .to_direct_handle(value.p())
    {
        rt::dcheck!(isolate.has_exception());
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If value is undefined, return the Record { [[PlainRelativeTo]]:
    // undefined, [[ZonedRelativeTo]]: undefined }.
    if is_undefined_object(value.deref_object()) {
        return just_2(Ptr::to(&mut rt::scoped(RelativeTo::new()).0));
    }
    // 3. Let offsetBehaviour be option.
    // 4. Let matchBehaviour be match-exactly.

    // This error is eventually thrown by step 6a; we perform a check early
    // so that we can optimize with InstanceType. Step 5-6 are unobservable
    // in this case.
    if !is_heap_object(value.deref_object()) {
        throw_new_error_3!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<37>(
                    Ptr::new(rt::literal(b"relativeTo must be object or string.\0")),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = cast::<HeapObject, Object, _, TaggedHeapObject>(value.deref_object()).map().instance_type();
    // 5. If value is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If value has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if is_js_temporal_zoned_date_time(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: undefined,
            // [[ZonedRelativeTo]]: value }.
            return just_2(Ptr::to(
                &mut rt::scoped(RelativeTo::with_val_zoned_date_time(shared_ptr::from_shared_ptr_2(Ptr::to(
                    &mut rt::scoped(
                        Ptr::to(
                            &mut rt::scoped(
                                cast::<JSTemporalZonedDateTime, Object, _, DirectHandle<JSTemporalZonedDateTime>>(
                                    value,
                                )
                                .wrapped_rust(),
                            )
                            .0,
                        )
                        .as_shared_ptr_move(),
                    )
                    .0,
                ))))
                .0,
            ));
        }
        // b. If value has an [[InitializedTemporalDate]] internal slot, then
        if is_js_temporal_plain_date(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: value, [[ZonedRelativeTo]]:
            // undefined }.
            return just_2(Ptr::to(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::from_shared_ptr_2(Ptr::to(
                    &mut rt::scoped(
                        Ptr::to(
                            &mut rt::scoped(
                                cast::<JSTemporalPlainDate, Object, _, DirectHandle<JSTemporalPlainDate>>(value)
                                    .wrapped_rust(),
                            )
                            .0,
                        )
                        .as_shared_ptr_move(),
                    )
                    .0,
                ))))
                .0,
            ));
        }
        // c. If value has an [[InitializedTemporalDateTime]] internal slot, then
        if is_js_temporal_plain_date_time(instance_type) {
            // i. Let plainDate be
            // !CreateTemporalDate(value.[[ISODateTime]].[[ISODate]],
            // value.[[Calendar]]).
            let date_record =
                get_partial_date_js_temporal_plain_date_time(cast::<JSTemporalPlainDateTime, Object, _, _>(value));
            rt::scoped!(unique_ptr<PlainDate, default_delete<PlainDate>>, plain_date = unique_ptr::<PlainDate, default_delete<PlainDate>>::from_ptrrtcvoid(Ptr::null()));
            if {
                rt::temp!(t, ResultPlainDate);
                PlainDate::from_partial(t.p(), date_record, optional_3::from_nullopt_t(NULLOPT));
                rt::scoped!(
                    Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>>,
                    t_2 = extract_rust_result_unique_ptr::<PlainDate>(isolate, t.live())
                );
                !t_2.move_to(plain_date.p())
            } {
                rt::dcheck!(isolate.has_exception());
                return Maybe::from_null_maybe_type(NULL_MAYBE);
            }
            // ii. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return just_2(Ptr::to(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::from_unique_ptr(plain_date.p()))).0,
            ));
        }
        // d. Let calendar be ? GetTemporalCalendarIdentifierWithISODefault(value).
        let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        let value_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(value);
        if !get_temporal_calendar_identifier_with_iso_default(isolate, value_recvr).to(kind.p()) {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // e. Let fields be ? PrepareCalendarFields(calendar, value, « year, month,
        // month-code, day », « hour, minute, second, millisecond, microsecond,
        // nanosecond, offset, time-zone », «»).
        rt::object!(fields = CombinedRecord::construct());
        if {
            rt::object!(
                Maybe<CombinedRecord>,
                t = prepare_calendar_fields(
                    isolate,
                    kind,
                    value_recvr,
                    flags::bitor(
                        flags::bitor(
                            flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                            calendar_fields_flag::OFFSET
                        ),
                        calendar_fields_flag::TIME_ZONE
                    ),
                    RequiredFields::None
                )
            );
            !t.move_to(fields)
        } {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        let mut partial = *NULL_PARTIAL_ZONED_DATE_TIME.p();
        // f. Let result be ? InterpretTemporalDateTimeFields(calendar, fields,
        // constrain).
        // g. Let timeZone be fields.[[TimeZone]].
        // h. Let offsetString be fields.[[OffsetString]].
        // j. Let isoDate be result.[[ISODate]].
        // k. Let time be result.[[Time]].
        let overflow = ArithmeticOverflow::CONSTRAIN;
        if !fields
            .regulate_partial_zoned_date_time(isolate, ArithmeticOverflow::from_arithmetic_overflow_value(overflow))
            .to_ptr(partial.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // We use different construction methods for ZonedDateTime in these two
        // branches, so we've pulled steps 7-12 into this branch

        // 7. If timeZone is unset, then
        if !partial.timezone.to_bool_2() {
            // a. Let plainDate be ? CreateTemporalDate(isoDate, calendar).
            rt::scoped!(unique_ptr<PlainDate, default_delete<PlainDate>>, plain_relative_to = unique_ptr::<PlainDate, default_delete<PlainDate>>::new());
            if {
                rt::temp!(t, ResultPlainDate);
                PlainDate::from_partial(t.p(), partial.date, optional_3::from_value_5(overflow));
                rt::scoped!(
                    Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>>,
                    t_2 = extract_rust_result_unique_ptr::<PlainDate>(isolate, t.live())
                );
                !t_2.move_to(plain_relative_to.p())
            } {
                rt::dcheck!(isolate.has_exception());
                return Maybe::from_null_maybe_type(NULL_MAYBE);
            }
            // b. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return just_2(Ptr::to(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::from_unique_ptr(plain_relative_to.p()))).0,
            ));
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

        rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zoned_relative_to = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
        if {
            rt::temp!(t, ResultZonedDateTime);
            ZonedDateTime::from_partial_with_provider(
                t.p(),
                partial,
                optional_3::from_value_5(overflow),
                optional_3::from_value_5(Disambiguation::COMPATIBLE),
                optional_3::from_value_5(OffsetDisambiguation::REJECT),
                time_zone_provider(),
            );
            rt::scoped!(
                Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
                t_2 = extract_rust_result_unique_ptr::<ZonedDateTime>(isolate, t.live())
            );
            !t_2.move_to(zoned_relative_to.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        just_2(Ptr::to(
            &mut rt::scoped(RelativeTo::with_val_zoned_date_time(shared_ptr::from_unique_ptr(zoned_relative_to.p()))).0,
        ))
    } else {
        // a. If value is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error_3!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<37>(
                        Ptr::new(rt::literal(b"relativeTo must be object or string.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = cast::<String, Object, _, DirectHandle<String>>(value);
        // b. Let result be ? ParseISODateTime(value, «
        // TemporalDateTimeString[+Zoned], TemporalDateTimeString[~Zoned] »). Rest
        // of the steps handled in Rust
        rt::scoped!(OwnedRelativeTo, relative_to = OwnedRelativeTo::new());
        rt::object!(result<OwnedRelativeTo, TemporalError>, mut rust_result = handle_string_encodings::<OwnedRelativeTo>(isolate, str_, Ptr::to(&mut rt::scoped::<function_15>(rt::function!(|ret: Ptr<result<OwnedRelativeTo, TemporalError>>, view: *mut string_view| {
            let view = *view;
            OwnedRelativeTo::from_utf8_with_provider(ret, view, time_zone_provider());
        })).0), Ptr::to(&mut rt::scoped::<function_16>(rt::function!(|ret: Ptr<result<OwnedRelativeTo, TemporalError>>, view: *mut u16string_view| {
            let view = *view;
            OwnedRelativeTo::from_utf16_with_provider(ret, view, time_zone_provider());
        })).0)));
        if !Ptr::to(&mut rt::scoped(extract_rust_result_owned_relative_to(isolate, rust_result.p())).0)
            .move_to(relative_to.p())
        {
            rt::dcheck!(isolate.has_exception());
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        just_2(Ptr::to(&mut rt::scoped(RelativeTo::with_owned(relative_to.p())).0))
    }
}

/// Generic function for all DifferenceTemporalFoo operations
///
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalinstant
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindate
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplaindatetime
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalplainyearmonth
/// https://tc39.es/proposal-temporal/#sec-temporal-differencetemporalzoneddatetime
pub unsafe fn generic_difference_temporal_js_temporal_instant(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSTemporalInstant>,
    other_obj: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = <DirectHandle<JSTemporalInstant>>::new();
    assign_return_on_exception!(other.p(), to_temporal_generic_js_temporal_instant(isolate, other_obj, method_name));
    let mut settings = DifferenceSettings {
        largest_unit: optional_3::from_nullopt_t(NULLOPT),
        smallest_unit: optional_3::from_nullopt_t(NULLOPT),
        rounding_mode: optional_3::from_nullopt_t(NULLOPT),
        increment: optional_2::from_nullopt_t(NULLOPT),
    };
    rt::scoped!(CppGCManagedPtr<Instant>, this_rust = handle.wrapped_rust());
    rt::scoped!(CppGCManagedPtr<Instant>, other_rust = other.wrapped_rust());
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(
        settings.p(),
        get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional_3::from_value_2(fallback_smallest_unit),
            method_name
        )
    );
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(ResultDuration);
    let object = this_rust.raw();
    operation.get::<unsafe fn(*mut ResultDuration, *mut Instant, *const Instant, DifferenceSettings), _>(object)(
        diff.p().raw(),
        operation.adjust(object).raw(),
        other_rust.deref().raw(),
        settings,
    );
    let _diff = rt::guard(diff.p());
    construct_rust_wrapping_type_result(isolate, diff.p())
}

pub unsafe fn generic_difference_temporal_js_temporal_plain_date(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSTemporalPlainDate>,
    other_obj: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = <DirectHandle<JSTemporalPlainDate>>::new();
    assign_return_on_exception!(other.p(), to_temporal_generic_js_temporal_plain_date(isolate, other_obj, method_name));
    let mut settings = DifferenceSettings {
        largest_unit: optional_3::from_nullopt_t(NULLOPT),
        smallest_unit: optional_3::from_nullopt_t(NULLOPT),
        rounding_mode: optional_3::from_nullopt_t(NULLOPT),
        increment: optional_2::from_nullopt_t(NULLOPT),
    };
    rt::scoped!(CppGCManagedPtr<PlainDate>, this_rust = handle.wrapped_rust());
    rt::scoped!(CppGCManagedPtr<PlainDate>, other_rust = other.wrapped_rust());
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a range_error exception.
    if this_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
        != other_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
    {
        throw_new_error!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(
        settings.p(),
        get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional_3::from_value_2(fallback_smallest_unit),
            method_name
        )
    );
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(ResultDuration);
    let object = this_rust.raw();
    operation.get::<unsafe fn(*mut ResultDuration, *mut PlainDate, *const PlainDate, DifferenceSettings), _>(object)(
        diff.p().raw(),
        operation.adjust(object).raw(),
        other_rust.deref().raw(),
        settings,
    );
    let _diff = rt::guard(diff.p());
    construct_rust_wrapping_type_result(isolate, diff.p())
}

pub unsafe fn generic_difference_temporal_js_temporal_plain_date_time(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSTemporalPlainDateTime>,
    other_obj: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = <DirectHandle<JSTemporalPlainDateTime>>::new();
    assign_return_on_exception!(
        other.p(),
        to_temporal_generic_js_temporal_plain_date_time(isolate, other_obj, method_name)
    );
    let mut settings = DifferenceSettings {
        largest_unit: optional_3::from_nullopt_t(NULLOPT),
        smallest_unit: optional_3::from_nullopt_t(NULLOPT),
        rounding_mode: optional_3::from_nullopt_t(NULLOPT),
        increment: optional_2::from_nullopt_t(NULLOPT),
    };
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, this_rust = handle.wrapped_rust());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, other_rust = other.wrapped_rust());
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a range_error exception.
    if this_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
        != other_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
    {
        throw_new_error!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(
        settings.p(),
        get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional_3::from_value_2(fallback_smallest_unit),
            method_name
        )
    );
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(ResultDuration);
    let object = this_rust.raw();
    operation
        .get::<unsafe fn(*mut ResultDuration, *mut PlainDateTime, *const PlainDateTime, DifferenceSettings), _>(object)(
        diff.p().raw(),
        operation.adjust(object).raw(),
        other_rust.deref().raw(),
        settings,
    );
    let _diff = rt::guard(diff.p());
    construct_rust_wrapping_type_result(isolate, diff.p())
}

pub unsafe fn generic_difference_temporal_js_temporal_plain_time(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSTemporalPlainTime>,
    other_obj: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = <DirectHandle<JSTemporalPlainTime>>::new();
    assign_return_on_exception!(other.p(), to_temporal_generic(isolate, other_obj, method_name));
    let mut settings = DifferenceSettings {
        largest_unit: optional_3::from_nullopt_t(NULLOPT),
        smallest_unit: optional_3::from_nullopt_t(NULLOPT),
        rounding_mode: optional_3::from_nullopt_t(NULLOPT),
        increment: optional_2::from_nullopt_t(NULLOPT),
    };
    rt::scoped!(CppGCManagedPtr<PlainTime>, this_rust = handle.wrapped_rust());
    rt::scoped!(CppGCManagedPtr<PlainTime>, other_rust = other.wrapped_rust());
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(
        settings.p(),
        get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional_3::from_value_2(fallback_smallest_unit),
            method_name
        )
    );
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(ResultDuration);
    let object = this_rust.raw();
    operation.get::<unsafe fn(*mut ResultDuration, *mut PlainTime, *const PlainTime, DifferenceSettings), _>(object)(
        diff.p().raw(),
        operation.adjust(object).raw(),
        other_rust.deref().raw(),
        settings,
    );
    let _diff = rt::guard(diff.p());
    construct_rust_wrapping_type_result(isolate, diff.p())
}

pub unsafe fn generic_difference_temporal_js_temporal_plain_year_month(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSTemporalPlainYearMonth>,
    other_obj: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = <DirectHandle<JSTemporalPlainYearMonth>>::new();
    assign_return_on_exception!(
        other.p(),
        to_temporal_generic_js_temporal_plain_year_month(isolate, other_obj, method_name)
    );
    let mut settings = DifferenceSettings {
        largest_unit: optional_3::from_nullopt_t(NULLOPT),
        smallest_unit: optional_3::from_nullopt_t(NULLOPT),
        rounding_mode: optional_3::from_nullopt_t(NULLOPT),
        increment: optional_2::from_nullopt_t(NULLOPT),
    };
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, this_rust = handle.wrapped_rust());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, other_rust = other.wrapped_rust());
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a range_error exception.
    if this_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
        != other_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
    {
        throw_new_error!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(
        settings.p(),
        get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional_3::from_value_2(fallback_smallest_unit),
            method_name
        )
    );
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(ResultDuration);
    let object = this_rust.raw();
    operation.get::<unsafe fn(*mut ResultDuration, *mut PlainYearMonth, *const PlainYearMonth, DifferenceSettings), _>(
        object,
    )(diff.p().raw(), operation.adjust(object).raw(), other_rust.deref().raw(), settings);
    let _diff = rt::guard(diff.p());
    construct_rust_wrapping_type_result(isolate, diff.p())
}

pub unsafe fn generic_difference_temporal_js_temporal_zoned_date_time(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    group: UnitGroup,
    fallback_smallest_unit: Unit,
    handle: DirectHandle<JSTemporalZonedDateTime>,
    other_obj: DirectHandle<Object, Handle<Object>>,
    options: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
    provider: Ptr<Provider>,
) -> MaybeDirectHandle<JSTemporalDuration> {
    // Steps are written for PlainDate, but are similar for other types

    // 1. Set other to ?ToTemporalDate(other).
    let mut other = <DirectHandle<JSTemporalZonedDateTime>>::new();
    assign_return_on_exception!(
        other.p(),
        to_temporal_generic_js_temporal_zoned_date_time(isolate, other_obj, method_name)
    );
    let mut settings = DifferenceSettings {
        largest_unit: optional_3::from_nullopt_t(NULLOPT),
        smallest_unit: optional_3::from_nullopt_t(NULLOPT),
        rounding_mode: optional_3::from_nullopt_t(NULLOPT),
        increment: optional_2::from_nullopt_t(NULLOPT),
    };
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, this_rust = handle.wrapped_rust());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, other_rust = other.wrapped_rust());
    // This step only exists for calendared types (everything other than PlainTime
    // and Instant)
    // 2. If CalendarEquals(temporalDate.[[Calendar]], other.[[Calendar]]) is
    // false, throw a range_error exception.
    if this_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
        != other_rust.arrow_mut().calendar().kind().to_any_calendar_kind_value()
    {
        throw_new_error!(isolate, new_range_error(MessageTemplate::MismatchedCalendars));
    }
    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let settings be ? GetDifferenceSettings(operation, resolvedOptions,
    // date, « », day, day).
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(
        settings.p(),
        get_difference_settings_without_checks(
            isolate,
            options,
            group,
            optional_3::from_value_2(fallback_smallest_unit),
            method_name
        )
    );
    // Remaining steps handled by temporal_rs
    // operation negation (step 6) is also handled in temporal_rs, we should not
    // negate again here.

    let mut diff = rt::room!(ResultDuration);
    let object = this_rust.raw();
    operation.get::<unsafe fn(
        *mut ResultDuration,
        *mut ZonedDateTime,
        *const ZonedDateTime,
        DifferenceSettings,
        *const Provider,
    ), _>(object)(
        diff.p().raw(), operation.adjust(object).raw(), other_rust.deref().raw(), settings, provider.raw()
    );
    let _diff = rt::guard(diff.p());
    construct_rust_wrapping_type_result(isolate, diff.p())
}

/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodate
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtodatetime
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtoyearmonth
/// https://tc39.es/proposal-temporal/#sec-temporal-adddurationtozoneddatetime
pub unsafe fn add_duration_to_generic_js_temporal_plain_date(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalPlainDate>,
    temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
    assign_return_on_exception!(other_duration.p(), to_temporal_duration(isolate, temporal_duration_like, method_name));
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust_object = temporal_js_type.wrapped_rust());
    // Remaining steps handled in Rust.
    let mut added = rt::room!(ResultPlainDate);
    let object = rust_object.raw();
    operation.get::<unsafe fn(*mut ResultPlainDate, *mut PlainDate, *const Duration, usize), _>(object)(
        added.p().raw(),
        operation.adjust(object).raw(),
        (*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref().raw(),
        rt::same_bytes(optional_3::from_value_2(overflow)),
    );
    let _added = rt::guard(added.p());
    construct_rust_wrapping_type_result(isolate, added.p())
}

pub unsafe fn add_duration_to_generic_js_temporal_plain_date_time(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalPlainDateTime>,
    temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
    assign_return_on_exception!(other_duration.p(), to_temporal_duration(isolate, temporal_duration_like, method_name));
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust_object = temporal_js_type.wrapped_rust());
    // Remaining steps handled in Rust.
    let mut added = rt::room!(ResultPlainDateTime);
    let object = rust_object.raw();
    operation.get::<unsafe fn(*mut ResultPlainDateTime, *mut PlainDateTime, *const Duration, usize), _>(object)(
        added.p().raw(),
        operation.adjust(object).raw(),
        (*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref().raw(),
        rt::same_bytes(optional_3::from_value_2(overflow)),
    );
    let _added = rt::guard(added.p());
    construct_rust_wrapping_type_result(isolate, added.p())
}

pub unsafe fn add_duration_to_generic_js_temporal_plain_year_month(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalPlainYearMonth>,
    temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
    assign_return_on_exception!(other_duration.p(), to_temporal_duration(isolate, temporal_duration_like, method_name));
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust_object = temporal_js_type.wrapped_rust());
    // Remaining steps handled in Rust.
    let mut added = rt::room!(ResultPlainYearMonth);
    let object = rust_object.raw();
    operation.get::<unsafe fn(*mut ResultPlainYearMonth, *mut PlainYearMonth, *const Duration, u32), _>(object)(
        added.p().raw(),
        operation.adjust(object).raw(),
        (*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref().raw(),
        rt::same_bytes(overflow),
    );
    let _added = rt::guard(added.p());
    construct_rust_wrapping_type_result(isolate, added.p())
}

pub unsafe fn add_duration_to_generic_js_temporal_zoned_date_time(
    isolate: Ptr<Isolate>,
    operation: rt::MemberFn,
    temporal_js_type: DirectHandle<JSTemporalZonedDateTime>,
    temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
    provider: Ptr<Provider>,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 1. Let duration be ? ToTemporalDuration(temporalDurationLike).
    let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
    assign_return_on_exception!(other_duration.p(), to_temporal_duration(isolate, temporal_duration_like, method_name));
    // 2. If operation is subtract, set duration to
    // CreateNegatedTemporalDuration(duration).

    // (handled by Rust, we should not double-negate)

    // 3. Let resolvedOptions be ?GetOptionsObject(options).
    // 4. Let overflow be ?GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust_object = temporal_js_type.wrapped_rust());
    // Remaining steps handled in Rust.
    let mut added = rt::room!(ResultZonedDateTime);
    let object = rust_object.raw();
    operation
        .get::<unsafe fn(*mut ResultZonedDateTime, *mut ZonedDateTime, *const Duration, usize, *const Provider), _>(
            object,
        )(
        added.p().raw(),
        operation.adjust(object).raw(),
        (*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref().raw(),
        rt::same_bytes(optional_3::from_value_2(overflow)),
        provider.raw(),
    );
    let _added = rt::guard(added.p());
    construct_rust_wrapping_type_result(isolate, added.p())
}

// ====== .with() methods ======

/// Helper for generic_with: extract relevant options from options_obj, call
/// .with() on Rust type.
///
/// Steps 8 and later from
/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
pub unsafe fn generic_with_helper_js_temporal_plain_date(
    isolate: Ptr<Isolate>,
    rust_object: Ptr<CppGCManagedPtr<PlainDate>>,
    fields: Ptr<CombinedRecord>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    let mut partial = PartialDate::new();
    if !fields.regulate(isolate, overflow).to_partial_date(partial.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Rest handled by Rust.
    rt::object!(ResultPlainDate, t = rust_object.with(partial, optional_3::from_value_2(overflow)));
    construct_rust_wrapping_type_result(isolate, t)
}

pub unsafe fn generic_with_helper_js_temporal_plain_date_time(
    isolate: Ptr<Isolate>,
    rust_object: Ptr<CppGCManagedPtr<PlainDateTime>>,
    fields: Ptr<CombinedRecord>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    let mut partial = PartialDateTime::new();
    if !fields.regulate_partial_date_time(isolate, overflow).to_partial_date_time(partial.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Rest handled by Rust.
    rt::object!(ResultPlainDateTime, t = rust_object.with(partial, optional_3::from_value_2(overflow)));
    construct_rust_wrapping_type_result(isolate, t)
}

pub unsafe fn generic_with_helper_js_temporal_plain_month_day(
    isolate: Ptr<Isolate>,
    rust_object: Ptr<CppGCManagedPtr<PlainMonthDay>>,
    fields: Ptr<CombinedRecord>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    let mut partial = PartialDate::new();
    if !fields.regulate(isolate, overflow).to_partial_date(partial.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Rest handled by Rust.
    rt::object!(ResultPlainMonthDay, t = rust_object.with(partial, optional_3::from_value_2(overflow)));
    construct_rust_wrapping_type_result(isolate, t)
}

pub unsafe fn generic_with_helper_js_temporal_plain_year_month(
    isolate: Ptr<Isolate>,
    rust_object: Ptr<CppGCManagedPtr<PlainYearMonth>>,
    fields: Ptr<CombinedRecord>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 8. Let resolvedOptions be ? GetOptionsObject(options).
    // 9. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    let mut overflow = ArithmeticOverflow::new();
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    let mut partial = PartialDate::new();
    if !fields.regulate(isolate, overflow).to_partial_date(partial.p()) {
        // DCHECK((isolate)->has_exception());
        return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
    }
    // Rest handled by Rust.
    rt::object!(ResultPlainYearMonth, t = rust_object.with(partial, optional_3::from_value_2(overflow)));
    construct_rust_wrapping_type_result(isolate, t)
}

/// ZonedDateTime needs to extract extra options
///
/// Steps 19 and later in
/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
pub unsafe fn generic_with_helper_js_temporal_zoned_date_time(
    isolate: Ptr<Isolate>,
    rust_object: Ptr<CppGCManagedPtr<ZonedDateTime>>,
    fields: Ptr<CombinedRecord>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 19. Let resolvedOptions be ? GetOptionsObject(options).

    // (Not explicitly needed since we use HandleUndefined methods)

    let mut disambiguation = Disambiguation::new();
    let mut offset_option = OffsetDisambiguation::new();
    let mut overflow = ArithmeticOverflow::new();
    // 20. Let disambiguation be
    // ? GetTemporalDisambiguationOption(resolvedOptions).
    assign_return_on_exception!(
        disambiguation.p(),
        get_temporal_disambiguation_option_handle_undefined(isolate, options_obj, method_name)
    );
    // 21. Let offset be ? GetTemporalOffsetOption(resolvedOptions, prefer).
    assign_return_on_exception!(
        offset_option.p(),
        get_temporal_offset_option_handle_undefined(
            isolate,
            options_obj,
            OffsetDisambiguation::from_offset_disambiguation_value(OffsetDisambiguation::PREFER),
            method_name
        )
    );
    // 22. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
    assign_return_on_exception!(
        overflow.p(),
        to_temporal_overflow_handle_undefined(
            isolate,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            method_name
        )
    );
    let mut partial = *NULL_PARTIAL_ZONED_DATE_TIME.p();
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(partial.p(), fields.regulate_partial_zoned_date_time(isolate, overflow));
    // Rest handled by Rust.
    rt::object!(
        ResultZonedDateTime,
        t = rust_object.with_with_provider(
            partial,
            optional_3::from_value_2(disambiguation),
            optional_3::from_value_2(offset_option),
            optional_3::from_value_2(overflow),
            time_zone_provider()
        )
    );
    construct_rust_wrapping_type_result(isolate, t)
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
///
/// The function has comments for PlainDate, but the non-Rust-side code for the
/// others is identical.
pub unsafe fn generic_with_js_temporal_plain_date(
    isolate: Ptr<Isolate>,
    this_obj: DirectHandle<JSTemporalPlainDate>,
    temporal_like_obj: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    flags: BytecodeGraphBuilderFlags,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDate> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // type_error exception.

    let mut is_partial = false;
    assign_return_on_exception!(is_partial.p(), is_partial_temporal_object(isolate, temporal_like_obj));
    if !is_partial {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<55>(WITH_NO_PARTIAL.p(), AllocationType::Young)
            )
        );
    }
    // is_partial_temporal_object only returns true for valid JSReceivers.
    let options_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(temporal_like_obj);
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust_object = this_obj.wrapped_rust());
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = rust_object.arrow_mut().calendar().kind();
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::object!(fields = CombinedRecord::construct());
    move_return_on_exception!(fields, isolate, kind, options_recvr, flags);
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by generic_with_helper.
    // Remaining steps handled by Rust code called by generic_with_helper.

    generic_with_helper_js_temporal_plain_date(isolate, rust_object.p(), fields, options_obj, method_name)
}

pub unsafe fn generic_with_js_temporal_plain_date_time(
    isolate: Ptr<Isolate>,
    this_obj: DirectHandle<JSTemporalPlainDateTime>,
    temporal_like_obj: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    flags: BytecodeGraphBuilderFlags,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // type_error exception.

    let mut is_partial = false;
    assign_return_on_exception!(is_partial.p(), is_partial_temporal_object(isolate, temporal_like_obj));
    if !is_partial {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<55>(WITH_NO_PARTIAL.p(), AllocationType::Young)
            )
        );
    }
    // is_partial_temporal_object only returns true for valid JSReceivers.
    let options_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(temporal_like_obj);
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust_object = this_obj.wrapped_rust());
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = rust_object.arrow_mut().calendar().kind();
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::object!(fields = CombinedRecord::construct());
    move_return_on_exception!(fields, isolate, kind, options_recvr, flags);
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by generic_with_helper.
    // Remaining steps handled by Rust code called by generic_with_helper.

    generic_with_helper_js_temporal_plain_date_time(isolate, rust_object.p(), fields, options_obj, method_name)
}

pub unsafe fn generic_with_js_temporal_plain_month_day(
    isolate: Ptr<Isolate>,
    this_obj: DirectHandle<JSTemporalPlainMonthDay>,
    temporal_like_obj: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    flags: BytecodeGraphBuilderFlags,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // type_error exception.

    let mut is_partial = false;
    assign_return_on_exception!(is_partial.p(), is_partial_temporal_object(isolate, temporal_like_obj));
    if !is_partial {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<55>(WITH_NO_PARTIAL.p(), AllocationType::Young)
            )
        );
    }
    // is_partial_temporal_object only returns true for valid JSReceivers.
    let options_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(temporal_like_obj);
    rt::scoped!(CppGCManagedPtr<PlainMonthDay>, rust_object = this_obj.wrapped_rust());
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = rust_object.arrow_mut().calendar().kind();
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::object!(fields = CombinedRecord::construct());
    move_return_on_exception!(fields, isolate, kind, options_recvr, flags);
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by generic_with_helper.
    // Remaining steps handled by Rust code called by generic_with_helper.

    generic_with_helper_js_temporal_plain_month_day(isolate, rust_object.p(), fields, options_obj, method_name)
}

pub unsafe fn generic_with_js_temporal_plain_year_month(
    isolate: Ptr<Isolate>,
    this_obj: DirectHandle<JSTemporalPlainYearMonth>,
    temporal_like_obj: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    flags: BytecodeGraphBuilderFlags,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // type_error exception.

    let mut is_partial = false;
    assign_return_on_exception!(is_partial.p(), is_partial_temporal_object(isolate, temporal_like_obj));
    if !is_partial {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<55>(WITH_NO_PARTIAL.p(), AllocationType::Young)
            )
        );
    }
    // is_partial_temporal_object only returns true for valid JSReceivers.
    let options_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(temporal_like_obj);
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust_object = this_obj.wrapped_rust());
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = rust_object.arrow_mut().calendar().kind();
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::object!(fields = CombinedRecord::construct());
    move_return_on_exception!(fields, isolate, kind, options_recvr, flags);
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by generic_with_helper.
    // Remaining steps handled by Rust code called by generic_with_helper.

    generic_with_helper_js_temporal_plain_year_month(isolate, rust_object.p(), fields, options_obj, method_name)
}

pub unsafe fn generic_with_js_temporal_zoned_date_time(
    isolate: Ptr<Isolate>,
    this_obj: DirectHandle<JSTemporalZonedDateTime>,
    temporal_like_obj: DirectHandle<Object, Handle<Object>>,
    options_obj: DirectHandle<Object, Handle<Object>>,
    flags: BytecodeGraphBuilderFlags,
    method_name: Ptr<i8>,
) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
    // 1. Let temporalDate be the this value.
    // 2. Perform ? RequireInternalSlot(temporalDate,
    // [[InitializedTemporalDate]]).

    // (handled by type system)

    // 3. If ? IsPartialTemporalObject(temporalDateLike) is false, throw a
    // type_error exception.

    let mut is_partial = false;
    assign_return_on_exception!(is_partial.p(), is_partial_temporal_object(isolate, temporal_like_obj));
    if !is_partial {
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                isolate.factory().new_string_from_static_chars::<55>(WITH_NO_PARTIAL.p(), AllocationType::Young)
            )
        );
    }
    // is_partial_temporal_object only returns true for valid JSReceivers.
    let options_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(temporal_like_obj);
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust_object = this_obj.wrapped_rust());
    // 4. Let calendar be temporalDate.[[Calendar]].
    let kind = rust_object.arrow_mut().calendar().kind();
    // 5. Let fields be ISODateToFields(calendar, temporalDate.[[ISODate]], date).

    // (handled in Rust code, not observable)

    // 6. Let partialDate be ? PrepareCalendarFields(calendar, temporalDateLike, «
    // year, month, month-code, day », « », partial).

    rt::object!(fields = CombinedRecord::construct());
    move_return_on_exception!(fields, isolate, kind, options_recvr, flags);
    // 7. Set fields to CalendarMergeFields(calendar, fields, partialDate).

    // (handled in Rust code, not observable)

    // Fetching options handled by generic_with_helper.
    // Remaining steps handled by Rust code called by generic_with_helper.

    generic_with_helper_js_temporal_zoned_date_time(isolate, rust_object.p(), fields, options_obj, method_name)
}

// ====== Misc ======

pub unsafe fn to_rust_time_zone(isolate: Ptr<Isolate>, tz: string_view) -> Maybe<TimeZone> {
    extract_rust_result_time_zone(isolate, Ptr::to(&mut TimeZone::try_from_str_with_provider(tz, time_zone_provider())))
}

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        years: DirectHandle<Object, Handle<Object>>,
        months: DirectHandle<Object, Handle<Object>>,
        weeks: DirectHandle<Object, Handle<Object>>,
        days: DirectHandle<Object, Handle<Object>>,
        hours: DirectHandle<Object, Handle<Object>>,
        minutes: DirectHandle<Object, Handle<Object>>,
        seconds: DirectHandle<Object, Handle<Object>>,
        milliseconds: DirectHandle<Object, Handle<Object>>,
        microseconds: DirectHandle<Object, Handle<Object>>,
        nanoseconds: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate.factory().new_string_from_ascii_checked(c"Temporal.Duration".p(), AllocationType::Young)
                )
            );
        }
        // 2. If years is undefined, let y be 0; else let y be
        // ? to_integer_if_integral(years).
        let mut y: isize = 0;
        if !is_undefined_object(years.deref_object()) {
            assign_return_on_exception!(y.p(), to_integer_type_if_integral(isolate, years));
        }
        // 3. If months is undefined, let mo be 0; else let mo be
        // ? to_integer_if_integral(months).
        let mut mo: isize = 0;
        if !is_undefined_object(months.deref_object()) {
            assign_return_on_exception!(mo.p(), to_integer_type_if_integral(isolate, months));
        }
        // 4. If weeks is undefined, let w be 0; else let w be
        // ? to_integer_if_integral(weeks).
        let mut w: isize = 0;
        if !is_undefined_object(weeks.deref_object()) {
            assign_return_on_exception!(w.p(), to_integer_type_if_integral(isolate, weeks));
        }
        // 5. If days is undefined, let d be 0; else let d be
        // ? to_integer_if_integral(days).
        let mut d: isize = 0;
        if !is_undefined_object(days.deref_object()) {
            assign_return_on_exception!(d.p(), to_integer_type_if_integral(isolate, days));
        }
        // 6. If hours is undefined, let h be 0; else let h be
        // ? to_integer_if_integral(hours).
        let mut h: isize = 0;
        if !is_undefined_object(hours.deref_object()) {
            assign_return_on_exception!(h.p(), to_integer_type_if_integral(isolate, hours));
        }
        // 7. If minutes is undefined, let m be 0; else let m be
        // ? to_integer_if_integral(minutes).
        let mut m: isize = 0;
        if !is_undefined_object(minutes.deref_object()) {
            assign_return_on_exception!(m.p(), to_integer_type_if_integral(isolate, minutes));
        }
        // 8. If seconds is undefined, let s be 0; else let s be
        // ? to_integer_if_integral(seconds).
        let mut s: isize = 0;
        if !is_undefined_object(seconds.deref_object()) {
            assign_return_on_exception!(s.p(), to_integer_type_if_integral(isolate, seconds));
        }
        // 9. If milliseconds is undefined, let ms be 0; else let ms be
        // ? to_integer_if_integral(milliseconds).
        let mut ms: isize = 0;
        if !is_undefined_object(milliseconds.deref_object()) {
            assign_return_on_exception!(ms.p(), to_integer_type_if_integral(isolate, milliseconds));
        }
        // 10. If microseconds is undefined, let mis be 0; else let mis be
        // ? to_integer_if_integral(microseconds).
        let mut mis: f64 = 0.0;
        if !is_undefined_object(microseconds.deref_object()) {
            assign_return_on_exception!(mis.p(), to_integer_if_integral(isolate, microseconds));
        }
        // 11. If nanoseconds is undefined, let ns be 0; else let ns be
        // ? to_integer_if_integral(nanoseconds).
        let mut ns: f64 = 0.0;
        if !is_undefined_object(nanoseconds.deref_object()) {
            assign_return_on_exception!(ns.p(), to_integer_if_integral(isolate, nanoseconds));
        }
        // 12. Return ?CreateTemporalDuration(y, mo, w, d, h, m, s, ms, mis, ns,
        // new_target).
        rt::object!(ResultDuration, t = Duration::create(y, mo, w, d, h, m, s, ms, mis, ns));
        construct_rust_wrapping_type_js_function_result(isolate, target, new_target, t)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        one_obj: DirectHandle<Object, Handle<Object>>,
        two_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = <DirectHandle<Self>>::new();
        assign_return_on_exception!(one.p(), to_temporal_duration(isolate, one_obj, METHOD_NAME.p().cast()));
        let mut two = <DirectHandle<Self>>::new();
        assign_return_on_exception!(two.p(), to_temporal_duration(isolate, two_obj, METHOD_NAME.p().cast()));
        rt::scoped!(RelativeTo, relative_to = RelativeTo::new());
        move_return_on_exception!(
            relative_to.p(),
            get_temporal_relative_to_option_handle_undefined(isolate, options_obj)
        );
        let mut comparison: i8 = 0;
        assign_return_on_exception!(
            comparison.p(),
            extract_rust_result::<_, _, UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>>(
                isolate,
                Ptr::to(&mut Ptr::to(&mut rt::scoped(one.wrapped_rust()).0).arrow_mut().compare_with_provider(
                    (*Ptr::to(&mut rt::scoped(two.wrapped_rust()).0)).deref(),
                    relative_to.to_rust(),
                    time_zone_provider()
                ))
            )
        );
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(comparison as i32),
            isolate,
        ))
    }
}

pub static METHOD_NAME: rt::Const<[i8; 26]> = rt::Const::new(rt::chars(b"Temporal.Duration.compare"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.from
    pub unsafe fn from(isolate: Ptr<Isolate>, item: DirectHandle<Object, Handle<Object>>) -> MaybeDirectHandle<Self> {
        to_temporal_duration(isolate, item, FROM_METHOD_NAME.p().cast())
    }
}

pub static FROM_METHOD_NAME: rt::Const<[i8; 23]> = rt::Const::new(rt::chars(b"Temporal.Duration.from"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
    pub unsafe fn round(
        isolate: Ptr<Isolate>,
        duration: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let duration be the this value.
        // 2. Perform ? RequireInternalSlot(duration,
        // [[InitializedTemporalDuration]]).

        // (handled by type system)
        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<34>(ROUND_TO_MISSING.p(), AllocationType::Young)
                )
            );
        }
        let factory = isolate.factory();
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<String, Object, _, DirectHandle<String>>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::from_handle_internalized_string(factory.smallest_unit_string()), DirectHandle::from_direct_handle(param_string), just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<27>(ROUND_TO_MUST_BE_OBJECT.p(), AllocationType::Young)
                    )
                );
            }
            round_to = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(round_to_obj);
        }
        // 6. Let smallestUnitPresent be true.
        // 7. Let largestUnitPresent be true.

        // (handled by Rust)

        // 8. NOTE: (...)

        // 9. Let largestUnit be ? GetTemporalUnitValuedOption(roundTo, "largestUnit",
        // unset).
        let mut largest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            round_to,
            DirectHandle::from_handle_internalized_string(isolate.factory().largest_unit_string()),
            DefaultValue::Unset,
            ROUND_METHOD_NAME.p().cast(),
        )
        .to_unit(largest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Let relativeToRecord be ? GetTemporalRelativeToOption(roundTo).
        // 11. Let zonedRelativeTo be relativeToRecord.[[ZonedRelativeTo]].
        // 12. Let plainRelativeTo be relativeToRecord.[[PlainRelativeTo]].

        rt::scoped!(RelativeTo, relative_to = RelativeTo::new());
        move_return_on_exception!(
            relative_to.p(),
            get_temporal_relative_to_option_handle_undefined(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(round_to)
            )
        );
        // 13. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        assign_return_on_exception!(rounding_increment.p(), get_rounding_increment_option(isolate, round_to));
        // 14. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                ROUND_METHOD_NAME.p().cast()
            )
        );
        // 15. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            round_to,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Unset,
            ROUND_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 16. Perform ? ValidateTemporalUnitValue(smallestUnit, datetime).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::DateTime,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // Rest of the steps handled in Rust

        let options = RoundingOptions {
            largest_unit,
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
            increment: optional_2::from_value_2(rounding_increment),
        };
        rt::object!(ResultDuration, mut rounded = Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().round_with_provider(options, relative_to.to_rust(), time_zone_provider()));
        construct_rust_wrapping_type_result(isolate, rounded.p())
    }
}

pub static ROUND_METHOD_NAME: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Temporal.Duration.prototype.round"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    pub unsafe fn total(
        isolate: Ptr<Isolate>,
        duration: DirectHandle<Self>,
        total_of_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Number> {
        // 1. Let duration be the this value.
        // 2. Perform ? RequireInternalSlot(duration,
        // [[InitializedTemporalDuration]]).

        // (handled by type system)

        // 3. If totalOf is undefined, throw a TypeError exception.
        if is_undefined_object(total_of_obj.deref_object()) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<33>(
                        Ptr::new(rt::literal(b"Must specify a totalOf parameter\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let factory = isolate.factory();
        // 4. If totalOf is a String, then
        let total_of: DirectHandle<JSReceiver>;
        if is_string(total_of_obj.deref_object()) {
            // a. Let paramString be totalOf.
            let param_string = cast::<String, Object, _, DirectHandle<String>>(total_of_obj);
            // b. Set totalOf to ! OrdinaryObjectCreate(null).
            total_of = <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
            // c. Perform ! CreateDataPropertyOrThrow(total_of, "unit", paramString).
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, total_of, DirectHandle::from_handle_internalized_string(factory.unit_string()), DirectHandle::from_direct_handle(param_string), just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, total_of, factory->unit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set totalOf to ? GetOptionsObject(totalOf).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(total_of_obj.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<27>(
                            Ptr::new(rt::literal(b"totalOf must be an object.\0")),
                            AllocationType::Young
                        )
                    )
                );
            }
            total_of = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(total_of_obj);
        }
        // 6. NOTE (...)

        // 7. Let relativeToRecord be ? GetTemporalRelativeToOption(totalOf).
        // 8. Let zonedRelativeTo be relativeToRecord.[[ZonedRelativeTo]].
        // 9. Let plainRelativeTo be relativeToRecord.[[PlainRelativeTo]].

        rt::scoped!(RelativeTo, relative_to = RelativeTo::new());
        move_return_on_exception!(
            relative_to.p(),
            get_temporal_relative_to_option_handle_undefined(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(total_of)
            )
        );
        // 10. Let unit be ? GetTemporalUnitValuedOption(totalOf, "unit", required).
        let mut unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            total_of,
            DirectHandle::from_handle_internalized_string(isolate.factory().unit_string()),
            DefaultValue::Required,
            TOTAL_METHOD_NAME.p().cast(),
        )
        .to_unit(unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 11. Perform ? ValidateTemporalUnitValue(unit, datetime).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            unit,
            UnitGroup::DateTime,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // We set required to true.
        // DCHECK(unit.has_value());
        // Remaining steps handled in Rust
        let mut ret_ = 0.0f64;
        assign_return_on_exception!(
            ret_.p(),
            extract_rust_result(
                isolate,
                Ptr::to(&mut Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().total_with_provider(
                    *unit.value_mut(),
                    relative_to.to_rust(),
                    time_zone_provider()
                ))
            )
        );
        MaybeDirectHandle::from_handle::<Number, _>(factory.new_number_young(ret_))
    }
}

pub static TOTAL_METHOD_NAME: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Temporal.Duration.prototype.total"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
    pub unsafe fn with(
        isolate: Ptr<Isolate>,
        duration: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        rt::local!(partial = PartialDuration::construct());
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_4!(partial, to_temporal_partial_duration_record(isolate, temporal_duration_like));
        if !partial.years.has_value() {
            partial.m().years =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().years());
        }
        if !partial.months.has_value() {
            partial.m().months =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().months());
        }
        if !partial.months.has_value() {
            partial.m().months =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().months());
        }
        if !partial.weeks.has_value() {
            partial.m().weeks =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().weeks());
        }
        if !partial.days.has_value() {
            partial.m().days =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().days());
        }
        if !partial.hours.has_value() {
            partial.m().hours =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().hours());
        }
        if !partial.minutes.has_value() {
            partial.m().minutes =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().minutes());
        }
        if !partial.seconds.has_value() {
            partial.m().seconds =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().seconds());
        }
        if !partial.milliseconds.has_value() {
            partial.m().milliseconds =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().milliseconds());
        }
        if !partial.microseconds.has_value() {
            partial.m().microseconds =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().microseconds());
        }
        if !partial.nanoseconds.has_value() {
            partial.m().nanoseconds =
                optional_2::from_value(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().nanoseconds());
        }
        rt::object!(ResultDuration, t = Duration::from_partial_duration(*partial));
        construct_rust_wrapping_type_result(isolate, t)
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
    pub unsafe fn sign(isolate: Ptr<Isolate>, duration: DirectHandle<Self>) -> MaybeDirectHandle<Smi> {
        let sign = Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().sign();
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(sign.to_sign_value()),
            isolate,
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
    pub unsafe fn blank(isolate: Ptr<Isolate>, duration: DirectHandle<Self>) -> MaybeDirectHandle<Oddball> {
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(
            Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().sign().to_sign_value()
                == TemporalRsSign::ZERO,
        ))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
    pub unsafe fn negated(isolate: Ptr<Isolate>, duration: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        construct_rust_wrapping_type(
            isolate,
            Ptr::to(&mut rt::scoped(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().negated()).0),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
    pub unsafe fn abs(isolate: Ptr<Isolate>, duration: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        construct_rust_wrapping_type(
            isolate,
            Ptr::to(&mut rt::scoped(Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().abs()).0),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        duration: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other_duration.p(),
            to_temporal_duration(isolate, other, ADD_METHOD_NAME.p().cast())
        );
        rt::object!(ResultDuration, mut result = (*Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut()).add((*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref()));
        construct_rust_wrapping_type_result(isolate, result.p())
    }
}

pub static ADD_METHOD_NAME: rt::Const<[i8; 32]> = rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
    pub unsafe fn subtract(
        isolate: Ptr<Isolate>,
        duration: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other_duration.p(),
            to_temporal_duration(isolate, other, SUBTRACT_METHOD_NAME.p().cast())
        );
        rt::object!(ResultDuration, mut result = Ptr::to(&mut rt::scoped(duration.wrapped_rust()).0).arrow_mut().subtract((*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref()));
        construct_rust_wrapping_type_result(isolate, result.p())
    }
}

pub static SUBTRACT_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.subtract"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        duration: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, TO_STRING_METHOD_NAME.p().cast())
        );
        // 5. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).

        let mut digits = Precision::new();
        assign_return_on_exception!(
            digits.p(),
            get_temporal_fractional_second_digits_option(isolate, options, TO_STRING_METHOD_NAME.p().cast())
        );
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Unset,
            TO_STRING_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // 8-17 performed by Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
        };
        generic_temporal_to_string_js_temporal_duration(
            isolate,
            duration,
            rt::MemberFn::new(
                Duration::to_string_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const Duration,
                        ToStringRoundingOptions,
                    ),
            ),
            rust_options,
        )
    }
}

pub static TO_STRING_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.toString"));

impl JSTemporalDuration {
    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tojson
    pub unsafe fn to_json(isolate: Ptr<Isolate>, duration: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_duration(
            isolate,
            duration,
            rt::MemberFn::new(
                Duration::to_string_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const Duration,
                        ToStringRoundingOptions,
                    ),
            ),
            *TO_STRING_AUTO.p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: Ptr<Isolate>,
        duration: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.duration.prototype.tolocalestring
        JSDurationFormat::temporal_to_locale_string(
            isolate,
            <DirectHandle<JSReceiver>>::from_direct_handle_js_temporal_duration(duration),
            locales,
            options,
        )
    }
}

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createtemporaldate
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object, Handle<Object>>,
        iso_month_obj: DirectHandle<Object, Handle<Object>>,
        iso_day_obj: DirectHandle<Object, Handle<Object>>,
        calendar_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate.factory().new_string_from_ascii_checked(c"Temporal.PlainDate".p(), AllocationType::Young)
                )
            );
        }
        // 2. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        assign_return_on_exception!(y.p(), to_integer_with_truncation(isolate, iso_year_obj));
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        assign_return_on_exception!(m.p(), to_integer_with_truncation(isolate, iso_month_obj));
        // 4. Let d be ? ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        assign_return_on_exception!(d.p(), to_integer_with_truncation(isolate, iso_day_obj));
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<25>(CALENDAR_MUST_BE_STRING.p(), AllocationType::Young)
                    )
                );
            }
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            assign_return_on_exception!(
                calendar.p(),
                canonicalize_calendar(isolate, cast::<String, Object, _, _>(calendar_like))
            );
        }
        // 8. If IsValidISODate(y, m, d) is false, throw a RangeError exception.
        if !is_valid_iso_date(y, m, d) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<18>(INVALID_ISO_DATE.p(), AllocationType::Young)
                )
            );
        }
        // Rest of the steps handled in Rust

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        rt::object!(ResultPlainDate, mut rust_object = PlainDate::try_new(rt::f64_to_i32(y), rt::f64_to_u8(m), rt::f64_to_u8(d), calendar));
        construct_rust_wrapping_type_js_function_result(isolate, target, new_target, rust_object.p())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        one_obj: DirectHandle<Object, Handle<Object>>,
        two_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            one.p(),
            to_temporal_date(isolate, one_obj, MaybeDirectHandle::new(), COMPARE_METHOD_NAME.p().cast())
        );
        let mut two = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            two.p(),
            to_temporal_date(isolate, two_obj, MaybeDirectHandle::new(), COMPARE_METHOD_NAME.p().cast())
        );
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(PlainDate::compare(
                (*Ptr::to(&mut rt::scoped(one.wrapped_rust()).0)).deref(),
                (*Ptr::to(&mut rt::scoped(two.wrapped_rust()).0)).deref(),
            ) as i32),
            isolate,
        ))
    }
}

pub static COMPARE_METHOD_NAME: rt::Const<[i8; 27]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.compare"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
    pub unsafe fn equals(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        other_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other.p(),
            to_temporal_date(isolate, other_obj, MaybeDirectHandle::new(), EQUALS_METHOD_NAME.p().cast())
        );
        let equals = Ptr::to(&mut rt::scoped(temporal_date.wrapped_rust()).0)
            .arrow_mut()
            .equals((*Ptr::to(&mut rt::scoped(other.wrapped_rust()).0)).deref());
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(equals))
    }
}

pub static EQUALS_METHOD_NAME: rt::Const<[i8; 36]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.equals"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
    pub unsafe fn to_plain_year_month(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainYearMonth> {
        generic_to_temporal_method(
            isolate,
            temporal_date,
            rt::MemberFn::new(
                PlainDate::to_plain_year_month_plain as unsafe fn(*mut ResultPlainYearMonth, *const PlainDate),
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
    pub unsafe fn to_plain_month_day(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainMonthDay> {
        generic_to_temporal_method(
            isolate,
            temporal_date,
            rt::MemberFn::new(
                PlainDate::to_plain_month_day_plain as unsafe fn(*mut ResultPlainMonthDay, *const PlainDate),
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
    pub unsafe fn to_plain_date_time(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        temporal_time_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        // 3. Let time be ? ToTimeRecordOrMidnight(temporalTime).
        rt::scoped!(CppGCManagedPtr<PlainTime>, maybe_time = CppGCManagedPtr::<PlainTime>::new());
        let mut time_output = <DirectHandle<JSTemporalPlainTime>>::new();
        move_return_on_exception!(
            maybe_time.p(),
            to_time_record_or_midnight(
                isolate,
                temporal_time_obj,
                time_output.p(),
                TO_PLAIN_DATE_TIME_METHOD_NAME.p().cast()
            )
        );
        // Rest of the steps handled in Rust.
        rt::scoped!(CppGCManagedPtr<PlainDate>, t = temporal_date.wrapped_rust());
        rt::object!(ResultPlainDateTime, t_2 = t.arrow_mut().to_plain_date_time(maybe_time.raw()));
        construct_rust_wrapping_type_result(isolate, t_2)
    }
}

pub static TO_PLAIN_DATE_TIME_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toPlainDateTime"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
    pub unsafe fn with(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        temporal_date_like_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        generic_with_js_temporal_plain_date(
            isolate,
            temporal_date,
            temporal_date_like_obj,
            options_obj,
            ALL_DATE_FLAGS,
            WITH_METHOD_NAME.p().cast(),
        )
    }
}

pub static WITH_METHOD_NAME: rt::Const<[i8; 34]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.with"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
    pub unsafe fn with_calendar(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = AnyCalendarKind::new();
        assign_return_on_exception!(calendar_kind.p(), to_temporal_calendar_identifier(isolate, calendar_id));
        // Rest of the steps handled in Rust
        construct_rust_wrapping_type(
            isolate,
            Ptr::to(
                &mut rt::scoped(
                    Ptr::to(&mut rt::scoped(temporal_date.wrapped_rust()).0).arrow_mut().with_calendar(calendar_kind),
                )
                .0,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
    pub unsafe fn to_zoned_date_time(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        item_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 1. Let temporalDate be the this value.
        // 2. Perform ? RequireInternalSlot(temporalDate,
        // [[InitializedTemporalDate]]).

        let mut time_zone = rt::room!(TimeZone);
        let mut temporal_time_obj = DirectHandle::<Object, Handle<Object>>::new();
        // 3. If item is an Object, then
        if is_js_receiver(item_obj.deref_object()) {
            let item = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item_obj);
            // a. Let timeZoneLike be ? Get(item, "timeZone").
            let mut time_zone_like = DirectHandle::<Object, Handle<Object>>::new();
            assign_return_on_exception_2!(
                time_zone_like.p(),
                JSReceiver::get_property(
                    isolate,
                    item,
                    DirectHandle::from_handle_internalized_string(isolate.factory().time_zone_string())
                )
            );
            // b. If timeZoneLike is undefined, then
            if is_undefined_object(time_zone_like.deref_object()) {
                // i. Let timeZone be ? ToTemporalTimeZoneIdentifier(item).
                move_return_on_exception_2!(
                    time_zone.p(),
                    to_temporal_time_zone_identifier(isolate, DirectHandle::from_direct_handle_js_receiver(item))
                );
                // ii. Let temporalTime be undefined.

                // c. Else,
            } else {
                // i. Let timeZone be ? ToTemporalTimeZoneIdentifier(timeZoneLike).
                move_return_on_exception_2!(time_zone.p(), to_temporal_time_zone_identifier(isolate, time_zone_like));
                // ii. Let temporalTime be ? Get(item, "plainTime").
                assign_return_on_exception_2!(
                    temporal_time_obj.p(),
                    JSReceiver::get_property(
                        isolate,
                        item,
                        DirectHandle::from_handle_internalized_string(isolate.factory().plain_time_string())
                    )
                );
            }
            // 4. Else,
        } else {
            // a. Let timeZone be ? ToTemporalTimeZoneIdentifier(item).
            move_return_on_exception_2!(time_zone.p(), to_temporal_time_zone_identifier(isolate, item_obj));
            // b. Let temporalTime be undefined.
        }
        let mut temporal_time = <DirectHandle<JSTemporalPlainTime>>::new();
        rt::scoped!(CppGCManagedPtr<PlainTime>, temporal_time_rust = CppGCManagedPtr::<PlainTime>::new());
        // 5. If temporalTime is undefined, then
        if temporal_time_obj.is_null() || is_undefined_object(temporal_time_obj.deref_object()) {
            // a. Let epochNs be ? GetStartOfDay(timeZone, temporalDate.[[ISODate]]).
            // (handled in Rust by temporal_time_rust being a null pointer)

            // 6. Else,
        } else {
            // a. Set temporalTime to ? ToTemporalTime(temporalTime).
            assign_return_on_exception!(
                temporal_time.p(),
                to_temporal_time(
                    isolate,
                    temporal_time_obj,
                    MaybeDirectHandle::new(),
                    TO_ZONED_DATE_TIME_METHOD_NAME.p().cast()
                )
            );
            temporal_time_rust.assign_move(Ptr::to(&mut rt::scoped(temporal_time.wrapped_rust()).0));
            // (Rest of the steps handled in Rust)
        }
        rt::scoped!(CppGCManagedPtr<PlainDate>, t = temporal_date.wrapped_rust());
        rt::object!(
            ResultZonedDateTime,
            t_2 = t.arrow_mut().to_zoned_date_time_with_provider(
                time_zone,
                temporal_time_rust.raw(),
                time_zone_provider()
            )
        );
        construct_rust_wrapping_type_result(isolate, t_2)
    }
}

pub static TO_ZONED_DATE_TIME_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.toZonedDateTime"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDate(add, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic_js_temporal_plain_date(
            isolate,
            rt::MemberFn::new(
                PlainDate::add_plain as unsafe fn(*mut ResultPlainDate, *const PlainDate, *const Duration, usize),
            ),
            temporal_date,
            temporal_duration_like,
            options_obj,
            JS_TEMPORAL_PLAIN_DATE_ADD_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_ADD_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.add"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.subtract
    pub unsafe fn subtract(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDate(subtract, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic_js_temporal_plain_date(
            isolate,
            rt::MemberFn::new(
                PlainDate::subtract_plain as unsafe fn(*mut ResultPlainDate, *const PlainDate, *const Duration, usize),
            ),
            temporal_date,
            temporal_duration_like,
            options_obj,
            JS_TEMPORAL_PLAIN_DATE_SUBTRACT_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_SUBTRACT_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.subtract"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
    pub unsafe fn until(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_plain_date(
            isolate,
            rt::MemberFn::new(
                PlainDate::until_plain
                    as unsafe fn(*mut ResultDuration, *const PlainDate, *const PlainDate, DifferenceSettings),
            ),
            UnitGroup::Date,
            Unit::new(Unit::DAY),
            handle,
            other,
            options,
            UNTIL_METHOD_NAME.p().cast(),
        )
    }
}

pub static UNTIL_METHOD_NAME: rt::Const<[i8; 35]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.until"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
    pub unsafe fn since(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_plain_date(
            isolate,
            rt::MemberFn::new(
                PlainDate::since_plain
                    as unsafe fn(*mut ResultDuration, *const PlainDate, *const PlainDate, DifferenceSettings),
            ),
            UnitGroup::Date,
            Unit::new(Unit::DAY),
            handle,
            other,
            options,
            SINCE_METHOD_NAME.p().cast(),
        )
    }
}

pub static SINCE_METHOD_NAME: rt::Const<[i8; 35]> = rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.since"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
    pub unsafe fn now_iso(
        isolate: Ptr<Isolate>,
        temporal_time_zone_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zdt = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
        move_return_on_exception!(zdt.p(), generic_temporal_now_iso(isolate, temporal_time_zone_like));
        construct_rust_wrapping_type(isolate, Ptr::to(&mut rt::scoped(zdt.to_plain_date()).0))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        item_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_date(
            isolate,
            item_obj,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            JS_TEMPORAL_PLAIN_DATE_FROM_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_FROM_METHOD_NAME: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.from"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, JS_TEMPORAL_PLAIN_DATE_TO_STRING_METHOD_NAME.p().cast())
        );
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        assign_return_on_exception!(
            show_calendar.p(),
            get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_DATE_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 5. Return TemporalDateToString(temporalDate, showCalendar).
        generic_temporal_to_string_js_temporal_plain_date_display_calendar(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainDate, u32)),
            show_calendar,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TO_STRING_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDate.prototype.toString"));

impl JSTemporalPlainDate {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
    pub unsafe fn to_json(isolate: Ptr<Isolate>, temporal_date: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_plain_date_display_calendar_value(
            isolate,
            temporal_date,
            rt::MemberFn::new(PlainDate::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainDate, u32)),
            DisplayCalendar::AUTO,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindate.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::from_direct_handle_js_temporal_plain_date(temporal_date),
            locales,
            options,
            RequiredOption::Date,
            DefaultsOption::Date,
            c"Temporal.PlainDate.prototype.toLocaleString".p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    pub unsafe fn get_epoch_milliseconds_for_utc(&self, isolate: Ptr<Isolate>) -> Maybe<isize> {
        extract_rust_result(
            isolate,
            Ptr::to(&mut Ptr::to(&mut rt::scoped(self.wrapped_rust()).0).arrow_mut().epoch_ms_for_utc()),
        )
    }
}

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createtemporaldatetime
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object, Handle<Object>>,
        iso_month_obj: DirectHandle<Object, Handle<Object>>,
        iso_day_obj: DirectHandle<Object, Handle<Object>>,
        hour_obj: DirectHandle<Object, Handle<Object>>,
        minute_obj: DirectHandle<Object, Handle<Object>>,
        second_obj: DirectHandle<Object, Handle<Object>>,
        millisecond_obj: DirectHandle<Object, Handle<Object>>,
        microsecond_obj: DirectHandle<Object, Handle<Object>>,
        nanosecond_obj: DirectHandle<Object, Handle<Object>>,
        calendar_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"Temporal.PlainDateTime".p(), AllocationType::Young)
                )
            );
        }
        // 2. Set isoYear to ?ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        assign_return_on_exception!(y.p(), to_integer_with_truncation(isolate, iso_year_obj));
        // 3. Set isoMonth to ?ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        assign_return_on_exception!(m.p(), to_integer_with_truncation(isolate, iso_month_obj));
        // 4. Set isoDay to ?ToIntegerWithTruncation(isoDay).
        let mut d: f64 = 0.0;
        assign_return_on_exception!(d.p(), to_integer_with_truncation(isolate, iso_day_obj));
        // 5. If hour is undefined, set hour to 0; else set hour to ?
        // to_integer_with_truncation(hour).
        let mut hour: f64 = 0.0;
        assign_return_on_exception!(hour.p(), to_integer_with_truncation_or_zero(isolate, hour_obj));
        // 6. If minute is undefined, set minute to 0; else set minute to ?
        // to_integer_with_truncation(minute).
        let mut minute: f64 = 0.0;
        if !is_undefined_object(minute_obj.deref_object()) {
            assign_return_on_exception!(minute.p(), to_integer_with_truncation_or_zero(isolate, minute_obj));
        }
        // 7. If second is undefined, set second to 0; else set second to ?
        // to_integer_with_truncation(second).
        let mut second: f64 = 0.0;
        if !is_undefined_object(second_obj.deref_object()) {
            assign_return_on_exception!(second.p(), to_integer_with_truncation_or_zero(isolate, second_obj));
        }
        // 8. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !is_undefined_object(millisecond_obj.deref_object()) {
            assign_return_on_exception!(millisecond.p(), to_integer_with_truncation_or_zero(isolate, millisecond_obj));
        }
        // 9. If microsecond is undefined, set microsecond to 0; else set microsecond
        // to ? ToIntegerWithTruncation(microsecond).

        let mut microsecond: f64 = 0.0;
        if !is_undefined_object(microsecond_obj.deref_object()) {
            assign_return_on_exception!(microsecond.p(), to_integer_with_truncation_or_zero(isolate, microsecond_obj));
        }
        // 10. If nanosecond is undefined, set nanosecond to 0; else set nanosecond to
        // ? ToIntegerWithTruncation(nanosecond).
        let mut nanosecond: f64 = 0.0;
        if !is_undefined_object(nanosecond_obj.deref_object()) {
            assign_return_on_exception!(nanosecond.p(), to_integer_with_truncation_or_zero(isolate, nanosecond_obj));
        }
        // 11. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 12. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<25>(CALENDAR_MUST_BE_STRING.p(), AllocationType::Young)
                    )
                );
            }
            // 13. Set calendar to ?CanonicalizeCalendar(calendar).
            assign_return_on_exception!(
                calendar.p(),
                canonicalize_calendar(isolate, cast::<String, Object, _, _>(calendar_like))
            );
        }
        // 14. If IsValidISODate(isoYear, isoMonth, isoDay) is false, throw a
        // range_error exception.
        if !is_valid_iso_date(y, m, d) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<18>(INVALID_ISO_DATE.p(), AllocationType::Young)
                )
            );
        }
        // 16. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a range_error exception.
        if !is_valid_time(hour, minute, second, millisecond, microsecond, nanosecond) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<13>(INVALID_TIME.p(), AllocationType::Young)
                )
            );
        }
        // Rest of the steps handled in Rust.

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        rt::object!(ResultPlainDateTime, mut rust_object = PlainDateTime::try_new(rt::f64_to_i32(y), rt::f64_to_u8(m), rt::f64_to_u8(d), rt::f64_to_u8(hour), rt::f64_to_u8(minute), rt::f64_to_u8(second), rt::f64_to_u16(millisecond), rt::f64_to_u16(microsecond), rt::f64_to_u16(nanosecond), calendar));
        construct_rust_wrapping_type_js_function_result(isolate, target, new_target, rust_object.p())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        item_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_date_time(
            isolate,
            item_obj,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            JS_TEMPORAL_PLAIN_DATE_TIME_FROM_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_FROM_METHOD_NAME: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.from"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        one_obj: DirectHandle<Object, Handle<Object>>,
        two_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            one.p(),
            to_temporal_date_time(
                isolate,
                one_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_DATE_TIME_COMPARE_METHOD_NAME.p().cast()
            )
        );
        let mut two = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            two.p(),
            to_temporal_date_time(
                isolate,
                two_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_DATE_TIME_COMPARE_METHOD_NAME.p().cast()
            )
        );
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(PlainDateTime::compare(
                (*Ptr::to(&mut rt::scoped(one.wrapped_rust()).0)).deref(),
                (*Ptr::to(&mut rt::scoped(two.wrapped_rust()).0)).deref(),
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
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other.p(),
            to_temporal_date_time(
                isolate,
                other_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_DATE_TIME_EQUALS_METHOD_NAME.p().cast()
            )
        );
        let equals = Ptr::to(&mut rt::scoped(date_time.wrapped_rust()).0)
            .arrow_mut()
            .equals((*Ptr::to(&mut rt::scoped(other.wrapped_rust()).0)).deref());
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(equals))
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_EQUALS_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.equals"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
    pub unsafe fn with(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        temporal_date_time_like_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        generic_with_js_temporal_plain_date_time(
            isolate,
            date_time,
            temporal_date_time_like_obj,
            options_obj,
            flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
            JS_TEMPORAL_PLAIN_DATE_TIME_WITH_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_WITH_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.with"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
    pub unsafe fn with_calendar(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = AnyCalendarKind::new();
        assign_return_on_exception!(calendar_kind.p(), to_temporal_calendar_identifier(isolate, calendar_id));
        // Rest of the steps handled in Rust
        construct_rust_wrapping_type(
            isolate,
            Ptr::to(
                &mut rt::scoped(
                    Ptr::to(&mut rt::scoped(temporal_date.wrapped_rust()).0).arrow_mut().with_calendar(calendar_kind),
                )
                .0,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplaintime
    pub unsafe fn with_plain_time(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        plain_time_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let time be ? ToTimeRecordOrMidnight(plainTimeLike).
        rt::scoped!(CppGCManagedPtr<PlainTime>, maybe_time = CppGCManagedPtr::<PlainTime>::new());
        let mut time_output = <DirectHandle<JSTemporalPlainTime>>::new();
        move_return_on_exception!(
            maybe_time.p(),
            to_time_record_or_midnight(
                isolate,
                plain_time_like,
                time_output.p(),
                WITH_PLAIN_TIME_METHOD_NAME.p().cast()
            )
        );
        // Rest of the steps handled in Rust.
        rt::scoped!(CppGCManagedPtr<PlainDateTime>, t = date_time.wrapped_rust());
        rt::object!(ResultPlainDateTime, t_2 = t.arrow_mut().with_time(maybe_time.raw()));
        construct_rust_wrapping_type_result(isolate, t_2)
    }
}

pub static WITH_PLAIN_TIME_METHOD_NAME: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.withPlainTime"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tozoneddatetime
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
    pub unsafe fn to_zoned_date_time(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        temporal_time_zone_like: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(TimeZone);
        move_return_on_exception_2!(time_zone.p(), to_temporal_time_zone_identifier(isolate, temporal_time_zone_like));
        // 4. Let resolvedOptions be ? GetOptionsObject(options).
        // 5. Let disambiguation be ?
        // GetTemporalDisambiguationOption(resolvedOptions).

        let mut disambiguation = Disambiguation::new();
        assign_return_on_exception!(
            disambiguation.p(),
            get_temporal_disambiguation_option_handle_undefined(
                isolate,
                options_obj,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_ZONED_DATE_TIME_METHOD_NAME.p().cast()
            )
        );
        // Rest of the steps handled in Rust.

        rt::scoped!(CppGCManagedPtr<PlainDateTime>, t = date_time.wrapped_rust());
        rt::object!(
            ResultZonedDateTime,
            t_2 = t.arrow_mut().to_zoned_date_time_with_provider(time_zone, disambiguation, time_zone_provider())
        );
        construct_rust_wrapping_type_result(isolate, t_2)
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_TO_ZONED_DATE_TIME_METHOD_NAME: rt::Const<[i8; 49]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.toZonedDateTime"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p().cast())
        );
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        assign_return_on_exception!(
            show_calendar.p(),
            get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = Precision::new();
        assign_return_on_exception!(
            digits.p(),
            get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 7. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 8. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).

        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Unset,
            JS_TEMPORAL_PLAIN_DATE_TIME_TO_STRING_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // Rest of the steps handled in Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
        };
        generic_temporal_to_string_js_temporal_plain_date_time_display_calendar(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_ixdtf_string_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const PlainDateTime,
                        ToStringRoundingOptions,
                        u32,
                    ),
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
    pub unsafe fn to_json(isolate: Ptr<Isolate>, date_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_plain_date_time_display_calendar_value(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_ixdtf_string_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const PlainDateTime,
                        ToStringRoundingOptions,
                        u32,
                    ),
            ),
            *TO_STRING_AUTO.p(),
            DisplayCalendar::AUTO,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaindatetime.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            <DirectHandle<JSReceiver>>::from_direct_handle_js_temporal_plain_date_time(date_time),
            locales,
            options,
            RequiredOption::Any,
            DefaultsOption::All,
            c"Temporal.PlainDateTime.prototype.toLocaleString".p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
    pub unsafe fn now_iso(
        isolate: Ptr<Isolate>,
        temporal_time_zone_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zdt = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
        move_return_on_exception!(zdt.p(), generic_temporal_now_iso(isolate, temporal_time_zone_like));
        construct_rust_wrapping_type(isolate, Ptr::to(&mut rt::scoped(zdt.to_plain_datetime()).0))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
    pub unsafe fn round(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let dateTime be the this value.
        // 2. Perform ? RequireInternalSlot(dateTime,
        // [[InitializedTemporalDateTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<34>(ROUND_TO_MISSING.p(), AllocationType::Young)
                )
            );
        }
        let factory = isolate.factory();
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<String, Object, _, DirectHandle<String>>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
            // c. c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::from_handle_internalized_string(factory.smallest_unit_string()), DirectHandle::from_direct_handle(param_string), just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<27>(ROUND_TO_MUST_BE_OBJECT.p(), AllocationType::Young)
                    )
                );
            }
            round_to = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(round_to_obj);
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        assign_return_on_exception!(rounding_increment.p(), get_rounding_increment_option(isolate, round_to));
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_PLAIN_DATE_TIME_ROUND_METHOD_NAME.p().cast()
            )
        );
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            round_to,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Required,
            JS_TEMPORAL_PLAIN_DATE_TIME_ROUND_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time, « day »).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_value_5(Unit::DAY)
        ));
        // Rest of the steps handled in Rust

        let options = RoundingOptions {
            largest_unit: optional_3::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
            increment: optional_2::from_value_2(rounding_increment),
        };
        rt::object!(ResultPlainDateTime, mut rounded = Ptr::to(&mut rt::scoped(date_time.wrapped_rust()).0).arrow_mut().round(options));
        construct_rust_wrapping_type_result(isolate, rounded.p())
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_ROUND_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDateTime(add, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic_js_temporal_plain_date_time(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::add_plain
                    as unsafe fn(*mut ResultPlainDateTime, *const PlainDateTime, *const Duration, usize),
            ),
            date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_ADD_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_ADD_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.add"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
    pub unsafe fn subtract(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToDateTime(subtract, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic_js_temporal_plain_date_time(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::subtract_plain
                    as unsafe fn(*mut ResultPlainDateTime, *const PlainDateTime, *const Duration, usize),
            ),
            date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_SUBTRACT_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_SUBTRACT_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.subtract"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
    pub unsafe fn until(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_plain_date_time(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::until_plain
                    as unsafe fn(*mut ResultDuration, *const PlainDateTime, *const PlainDateTime, DifferenceSettings),
            ),
            UnitGroup::DateTime,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_UNTIL_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_UNTIL_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.until"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
    pub unsafe fn since(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_plain_date_time(
            isolate,
            rt::MemberFn::new(
                PlainDateTime::since_plain
                    as unsafe fn(*mut ResultDuration, *const PlainDateTime, *const PlainDateTime, DifferenceSettings),
            ),
            UnitGroup::DateTime,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_DATE_TIME_SINCE_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_DATE_TIME_SINCE_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.since"));

impl JSTemporalPlainDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        generic_to_temporal_method_val_js_temporal_plain_date_time(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_plain_date_plain
                    as unsafe fn(*const PlainDateTime) -> unique_ptr<PlainDate, default_delete<PlainDate>>,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
    pub unsafe fn to_plain_time(
        isolate: Ptr<Isolate>,
        date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainTime> {
        generic_to_temporal_method_val_js_temporal_plain_date_time(
            isolate,
            date_time,
            rt::MemberFn::new(
                PlainDateTime::to_plain_time_plain
                    as unsafe fn(*const PlainDateTime) -> unique_ptr<PlainTime, default_delete<PlainTime>>,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    pub unsafe fn get_epoch_milliseconds_for_utc(&self, isolate: Ptr<Isolate>) -> Maybe<isize> {
        extract_rust_result(
            isolate,
            Ptr::to(&mut Ptr::to(&mut rt::scoped(self.wrapped_rust()).0).arrow_mut().epoch_ms_for_utc()),
        )
    }
}

impl JSTemporalPlainMonthDay {
    /// ##sec-temporal.plainmonthday
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_month_obj: DirectHandle<Object, Handle<Object>>,
        iso_day_obj: DirectHandle<Object, Handle<Object>>,
        calendar_like: DirectHandle<Object, Handle<Object>>,
        reference_iso_year_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"Temporal.PlainYearMonth".p(), AllocationType::Young)
                )
            );
        }
        // 2. If referenceISOYear is undefined, then
        // a. Set referenceISOYear to 1𝔽.
        let mut reference_iso_year: f64 = 1972.0;
        // 3. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        assign_return_on_exception!(m.p(), to_integer_with_truncation(isolate, iso_month_obj));
        // 4. Let d be ? ToIntegerWithTruncation(isoYear).
        let mut d: f64 = 0.0;
        assign_return_on_exception!(d.p(), to_integer_with_truncation(isolate, iso_day_obj));
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<25>(CALENDAR_MUST_BE_STRING.p(), AllocationType::Young)
                    )
                );
            }
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            assign_return_on_exception!(
                calendar.p(),
                canonicalize_calendar(isolate, cast::<String, Object, _, _>(calendar_like))
            );
        }
        if !is_undefined_object(reference_iso_year_obj.deref_object()) {
            assign_return_on_exception!(
                reference_iso_year.p(),
                to_integer_with_truncation(isolate, reference_iso_year_obj)
            );
        }
        // 9. If IsValidISODate(ref, m, d) is false, throw a RangeError exception.
        if !is_valid_iso_date(reference_iso_year, m, d) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<18>(INVALID_ISO_DATE.p(), AllocationType::Young)
                )
            );
        }
        // Rest of the steps handled in Rust.

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        rt::object!(ResultPlainMonthDay, mut rust_object = PlainMonthDay::try_new_with_overflow(rt::f64_to_u8(m), rt::f64_to_u8(d), calendar, ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::REJECT), optional_2::<i32>::from_value(rt::f64_to_i32(reference_iso_year))));
        construct_rust_wrapping_type_js_function_result(isolate, target, new_target, rust_object.p())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        item_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_month_day(
            isolate,
            item_obj,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            JS_TEMPORAL_PLAIN_MONTH_DAY_FROM_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_FROM_METHOD_NAME: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.from"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    pub unsafe fn equals(
        isolate: Ptr<Isolate>,
        month_day: DirectHandle<Self>,
        other_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other.p(),
            to_temporal_month_day(
                isolate,
                other_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_MONTH_DAY_EQUALS_METHOD_NAME.p().cast()
            )
        );
        let equals = Ptr::to(&mut rt::scoped(month_day.wrapped_rust()).0)
            .arrow_mut()
            .equals((*Ptr::to(&mut rt::scoped(other.wrapped_rust()).0)).deref());
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(equals))
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_EQUALS_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.prototype.equals"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
    pub unsafe fn with(
        isolate: Ptr<Isolate>,
        temporal_month_day: DirectHandle<Self>,
        temporal_month_day_like_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 6. Let partialMonthDay be ? PrepareCalendarFields(calendar,
        // temporalMonthDayLike, « year, month, month-code, day », « », partial).
        generic_with_js_temporal_plain_month_day(
            isolate,
            temporal_month_day,
            temporal_month_day_like_obj,
            options_obj,
            flags::bitor(
                bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
                calendar_fields_flag::DAY,
            ),
            JS_TEMPORAL_PLAIN_MONTH_DAY_WITH_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_WITH_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.with"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: Ptr<Isolate>,
        month_day: DirectHandle<Self>,
        item_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        // 1. Let monthDay be the this value.
        // 2. Perform ? RequireInternalSlot(monthDay,
        // [[InitializedTemporalMonthDay]]).

        // (handled by type system)

        // 3. If item is not an Object, then
        if !is_js_receiver(item_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate
                        .factory()
                        .new_string_from_static_chars::<33>(YEAR_MUST_BE_OBJECT.p(), AllocationType::Young)
                )
            );
        }
        let item = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item_obj);
        // 4. Let calendar be monthDay.[[Calendar]].
        let calendar = Ptr::to(&mut rt::scoped(month_day.wrapped_rust()).0).arrow_mut().calendar().kind();
        // 5. Let fields be ISODateToFields(calendar, monthDay.[[ISODate]],
        // month-day).

        // (handled in Rust)

        // 6. Let inputFields be ? PrepareCalendarFields(calendar, item, « year », «
        // », « »).

        rt::object!(fields = CombinedRecord::construct());
        if {
            rt::object!(
                Maybe<CombinedRecord>,
                t = prepare_calendar_fields(
                    isolate,
                    calendar,
                    item,
                    BytecodeGraphBuilderFlags::from_flag(calendar_fields_flag::YEAR_FIELDS),
                    RequiredFields::None
                )
            );
            !t.move_to(fields)
        } {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut partial_date = *NULL_PARTIAL_DATE.p();
        if !fields
            .regulate(isolate, ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN))
            .to_partial_date(partial_date.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::scoped!(CppGCManagedPtr<PlainMonthDay>, t = month_day.wrapped_rust());
        rt::object!(ResultPlainDate, t_2 = t.arrow_mut().to_plain_date(optional_3::from_value_4(partial_date.p())));
        construct_rust_wrapping_type_result(isolate, t_2)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        month_day: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, JS_TEMPORAL_PLAIN_MONTH_DAY_TO_STRING_METHOD_NAME.p().cast())
        );
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        assign_return_on_exception!(
            show_calendar.p(),
            get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_MONTH_DAY_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 5. Return TemporalYearMonthToString(monthDay, showCalendar).
        generic_temporal_to_string_js_temporal_plain_month_day_display_calendar(
            isolate,
            month_day,
            rt::MemberFn::new(
                PlainMonthDay::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainMonthDay, u32),
            ),
            show_calendar,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_MONTH_DAY_TO_STRING_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.PlainMonthDay.prototype.toString"));

impl JSTemporalPlainMonthDay {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tojson
    pub unsafe fn to_json(isolate: Ptr<Isolate>, month_day: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_plain_month_day_display_calendar_value(
            isolate,
            month_day,
            rt::MemberFn::new(
                PlainMonthDay::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainMonthDay, u32),
            ),
            DisplayCalendar::AUTO,
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: Ptr<Isolate>,
        month_day: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainmonthday.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::from_direct_handle_js_temporal_plain_month_day(month_day),
            locales,
            options,
            RequiredOption::Date,
            DefaultsOption::Date,
            c"Temporal.PlainMonthDay.prototype.toLocaleString".p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalmonthday
    pub unsafe fn get_epoch_milliseconds_for_utc(&self, isolate: Ptr<Isolate>) -> Maybe<isize> {
        extract_rust_result(
            isolate,
            Ptr::to(&mut Ptr::to(&mut rt::scoped(self.wrapped_rust()).0).arrow_mut().epoch_ms_for_utc()),
        )
    }
}

impl JSTemporalPlainYearMonth {
    /// ##sec-temporal.plainyearmonth
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        iso_year_obj: DirectHandle<Object, Handle<Object>>,
        iso_month_obj: DirectHandle<Object, Handle<Object>>,
        calendar_like: DirectHandle<Object, Handle<Object>>,
        reference_iso_day_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"Temporal.PlainYearMonth".p(), AllocationType::Young)
                )
            );
        }
        // 2. If referenceISODay is undefined, then
        // a. Set referenceISODay to 1𝔽.
        let mut reference_iso_day: f64 = 1.0;
        // 3. Let y be ? ToIntegerWithTruncation(isoYear).
        let mut y: f64 = 0.0;
        assign_return_on_exception!(y.p(), to_integer_with_truncation(isolate, iso_year_obj));
        // 4. Let m be ? ToIntegerWithTruncation(isoMonth).
        let mut m: f64 = 0.0;
        assign_return_on_exception!(m.p(), to_integer_with_truncation(isolate, iso_month_obj));
        // 5. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        if !is_undefined_object(calendar_like.deref_object()) {
            // 6. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<25>(CALENDAR_MUST_BE_STRING.p(), AllocationType::Young)
                    )
                );
            }
            // 7. Set calendar to ?CanonicalizeCalendar(calendar).
            assign_return_on_exception!(
                calendar.p(),
                canonicalize_calendar(isolate, cast::<String, Object, _, _>(calendar_like))
            );
        }
        if !is_undefined_object(reference_iso_day_obj.deref_object()) {
            assign_return_on_exception!(
                reference_iso_day.p(),
                to_integer_with_truncation(isolate, reference_iso_day_obj)
            );
        }
        // 9. If IsValidISODate(y, m, ref) is false, throw a RangeError exception.
        if !is_valid_iso_date(y, m, reference_iso_day) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<18>(INVALID_ISO_DATE.p(), AllocationType::Young)
                )
            );
        }
        // Rest of the steps handled in Rust.

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code.
        rt::object!(ResultPlainYearMonth, mut rust_object = PlainYearMonth::try_new_with_overflow(rt::f64_to_i32(y), rt::f64_to_u8(m), optional_2::<u8>::from_value(rt::f64_to_u8(reference_iso_day)), calendar, ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::REJECT)));
        construct_rust_wrapping_type_js_function_result(isolate, target, new_target, rust_object.p())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        item_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_year_month(
            isolate,
            item_obj,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_FROM_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_FROM_METHOD_NAME: rt::Const<[i8; 29]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.from"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        one_obj: DirectHandle<Object, Handle<Object>>,
        two_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            one.p(),
            to_temporal_year_month(
                isolate,
                one_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_YEAR_MONTH_COMPARE_METHOD_NAME.p().cast()
            )
        );
        let mut two = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            two.p(),
            to_temporal_year_month(
                isolate,
                two_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_YEAR_MONTH_COMPARE_METHOD_NAME.p().cast()
            )
        );
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(PlainYearMonth::compare(
                (*Ptr::to(&mut rt::scoped(one.wrapped_rust()).0)).deref(),
                (*Ptr::to(&mut rt::scoped(two.wrapped_rust()).0)).deref(),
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
        isolate: Ptr<Isolate>,
        year_month: DirectHandle<Self>,
        other_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other.p(),
            to_temporal_year_month(
                isolate,
                other_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_YEAR_MONTH_EQUALS_METHOD_NAME.p().cast()
            )
        );
        let equals = Ptr::to(&mut rt::scoped(year_month.wrapped_rust()).0)
            .arrow_mut()
            .equals((*Ptr::to(&mut rt::scoped(other.wrapped_rust()).0)).deref());
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(equals))
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_EQUALS_METHOD_NAME: rt::Const<[i8; 41]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.equals"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        year_month: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToYearMonth(add, temporalDate, temporalDurationLike,
        // options).
        add_duration_to_generic_js_temporal_plain_year_month(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::add_plain
                    as unsafe fn(*mut ResultPlainYearMonth, *const PlainYearMonth, *const Duration, u32),
            ),
            year_month,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_ADD_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_ADD_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.add"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
    pub unsafe fn subtract(
        isolate: Ptr<Isolate>,
        year_month: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToYearMonth(subtract, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic_js_temporal_plain_year_month(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::subtract_plain
                    as unsafe fn(*mut ResultPlainYearMonth, *const PlainYearMonth, *const Duration, u32),
            ),
            year_month,
            temporal_duration_like,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_SUBTRACT_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_SUBTRACT_METHOD_NAME: rt::Const<[i8; 43]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.subtract"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
    pub unsafe fn until(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        // Uplifted from step 5 of DifferenceTemporalPlainYearMonth
        //
        // (Differ..YearMonth) 5. Let settings be
        // ? GetDifferenceSettings(operation, resolvedOptions, date, « week, day »,
        // month, year).
        generic_difference_temporal_js_temporal_plain_year_month(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::until_plain
                    as unsafe fn(*mut ResultDuration, *const PlainYearMonth, *const PlainYearMonth, DifferenceSettings),
            ),
            UnitGroup::Date,
            Unit::new(Unit::MONTH),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_UNTIL_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_UNTIL_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.until"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaindyearmonth.prototype.since
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
    pub unsafe fn since(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        // Uplifted from step 5 of DifferenceTemporalPlainYearMonth
        //
        // (Differ..YearMonth) 5. Let settings be
        // ? GetDifferenceSettings(operation, resolvedOptions, date, « week, day »,
        // month, year).
        generic_difference_temporal_js_temporal_plain_year_month(
            isolate,
            rt::MemberFn::new(
                PlainYearMonth::since_plain
                    as unsafe fn(*mut ResultDuration, *const PlainYearMonth, *const PlainYearMonth, DifferenceSettings),
            ),
            UnitGroup::Date,
            Unit::new(Unit::MONTH),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_YEAR_MONTH_SINCE_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_SINCE_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.since"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
    pub unsafe fn with(
        isolate: Ptr<Isolate>,
        temporal_year_month: DirectHandle<Self>,
        temporal_year_month_like_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        generic_with_js_temporal_plain_year_month(
            isolate,
            temporal_year_month,
            temporal_year_month_like_obj,
            options_obj,
            bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
            JS_TEMPORAL_PLAIN_YEAR_MONTH_WITH_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_YEAR_MONTH_WITH_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainYearMonth.prototype.with"));

impl JSTemporalPlainYearMonth {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: Ptr<Isolate>,
        year_month: DirectHandle<Self>,
        item_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        // 1. Let yearMonth be the this value.
        // 2. Perform ? RequireInternalSlot(yearMonth,
        // [[InitializedTemporalYearMonth]]).

        // (handled by type system)

        // 3. If item is not an Object, then
        if !is_js_receiver(item_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate
                        .factory()
                        .new_string_from_static_chars::<33>(YEAR_MUST_BE_OBJECT.p(), AllocationType::Young)
                )
            );
        }
        let item = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item_obj);
        // 4. Let calendar be yearMonth.[[Calendar]].
        let calendar = Ptr::to(&mut rt::scoped(year_month.wrapped_rust()).0).arrow_mut().calendar().kind();
        // 5. Let fields be ISODateToFields(calendar, yearMonth.[[ISODate]],
        // year-month).

        // (handled in Rust)

        // 6. Let inputFields be ? PrepareCalendarFields(calendar, item, « day », « »,
        // « »).

        rt::object!(fields = CombinedRecord::construct());
        if {
            rt::object!(
                Maybe<CombinedRecord>,
                t = prepare_calendar_fields(
                    isolate,
                    calendar,
                    item,
                    BytecodeGraphBuilderFlags::from_flag(calendar_fields_flag::DAY),
                    RequiredFields::None
                )
            );
            !t.move_to(fields)
        } {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let mut partial_date = *NULL_PARTIAL_DATE.p();
        if !fields
            .regulate(isolate, ArithmeticOverflow::from_arithmetic_overflow_value(ArithmeticOverflow::CONSTRAIN))
            .to_partial_date(partial_date.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::scoped!(CppGCManagedPtr<PlainYearMonth>, t = year_month.wrapped_rust());
        rt::object!(ResultPlainDate, t_2 = t.arrow_mut().to_plain_date(optional_3::from_value_4(partial_date.p())));
        construct_rust_wrapping_type_result(isolate, t_2)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        year_month: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, JS_TEMPORAL_PLAIN_YEAR_MONTH_TO_STRING_METHOD_NAME.p().cast())
        );
        // 4. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        assign_return_on_exception!(
            show_calendar.p(),
            get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_YEAR_MONTH_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 5. Return TemporalYearMonthToString(yearMonth, showCalendar).
        generic_temporal_to_string_js_temporal_plain_year_month_display_calendar(
            isolate,
            year_month,
            rt::MemberFn::new(
                PlainYearMonth::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainYearMonth, u32),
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
        isolate: Ptr<Isolate>,
        year_month: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plainyearmonth.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::from_direct_handle_js_temporal_plain_year_month(year_month),
            locales,
            options,
            RequiredOption::Date,
            DefaultsOption::Date,
            c"Temporal.PlainYearMonth.prototype.toLocaleString".p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporalyearmonth
    pub unsafe fn get_epoch_milliseconds_for_utc(&self, isolate: Ptr<Isolate>) -> Maybe<isize> {
        extract_rust_result(
            isolate,
            Ptr::to(&mut Ptr::to(&mut rt::scoped(self.wrapped_rust()).0).arrow_mut().epoch_ms_for_utc()),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tojson
    pub unsafe fn to_json(isolate: Ptr<Isolate>, year_month: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_plain_year_month_display_calendar_value(
            isolate,
            year_month,
            rt::MemberFn::new(
                PlainYearMonth::to_ixdtf_string_plain as unsafe fn(*mut string, *const PlainYearMonth, u32),
            ),
            DisplayCalendar::AUTO,
        )
    }
}

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal-plaintime-constructor
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        hour_obj: DirectHandle<Object, Handle<Object>>,
        minute_obj: DirectHandle<Object, Handle<Object>>,
        second_obj: DirectHandle<Object, Handle<Object>>,
        millisecond_obj: DirectHandle<Object, Handle<Object>>,
        microsecond_obj: DirectHandle<Object, Handle<Object>>,
        nanosecond_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate.factory().new_string_from_ascii_checked(c"Temporal.PlainTime".p(), AllocationType::Young)
                )
            );
        }
        // 2. If hour is undefined, set hour to 0; else set hour to ?
        // to_integer_with_truncation(hour).
        let mut hour: f64 = 0.0;
        if !is_undefined_object(hour_obj.deref_object()) {
            assign_return_on_exception!(hour.p(), to_integer_with_truncation_or_zero(isolate, hour_obj));
        }
        // 3. If minute is undefined, set minute to 0; else set minute to ?
        // to_integer_with_truncation(minute).
        let mut minute: f64 = 0.0;
        if !is_undefined_object(minute_obj.deref_object()) {
            assign_return_on_exception!(minute.p(), to_integer_with_truncation_or_zero(isolate, minute_obj));
        }
        // 4. If second is undefined, set second to 0; else set second to ?
        // to_integer_with_truncation(second).
        let mut second: f64 = 0.0;
        if !is_undefined_object(second_obj.deref_object()) {
            assign_return_on_exception!(second.p(), to_integer_with_truncation_or_zero(isolate, second_obj));
        }
        // 5. If millisecond is undefined, set millisecond to 0; else set millisecond
        // to ? ToIntegerWithTruncation(millisecond).
        let mut millisecond: f64 = 0.0;
        if !is_undefined_object(millisecond_obj.deref_object()) {
            assign_return_on_exception!(millisecond.p(), to_integer_with_truncation_or_zero(isolate, millisecond_obj));
        }
        // 6. If microsecond is undefined, set microsecond to 0; else set microsecond
        // to ? ToIntegerWithTruncation(microsecond).

        let mut microsecond: f64 = 0.0;
        if !is_undefined_object(microsecond_obj.deref_object()) {
            assign_return_on_exception!(microsecond.p(), to_integer_with_truncation_or_zero(isolate, microsecond_obj));
        }
        // 7. If nanosecond is undefined, set nanosecond to 0; else set nanosecond to
        // ? ToIntegerWithTruncation(nanosecond).

        let mut nanosecond: f64 = 0.0;
        if !is_undefined_object(nanosecond_obj.deref_object()) {
            assign_return_on_exception!(nanosecond.p(), to_integer_with_truncation_or_zero(isolate, nanosecond_obj));
        }
        // 8. If IsValidTime(hour, minute, second, millisecond, microsecond,
        // nanosecond) is false, throw a range_error exception.
        if !is_valid_time(hour, minute, second, millisecond, microsecond, nanosecond) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<13>(INVALID_TIME.p(), AllocationType::Young)
                )
            );
        }
        // Rest of the steps handled in Rust

        // These static_casts are fine to perform since is_valid* will have constrained
        // these values to range already.
        // https://github.com/boa-dev/temporal/issues/334 for moving this logic into
        // the Rust code
        rt::object!(ResultPlainTime, mut rust_object = PlainTime::try_new(rt::f64_to_u8(hour), rt::f64_to_u8(minute), rt::f64_to_u8(second), rt::f64_to_u16(millisecond), rt::f64_to_u16(microsecond), rt::f64_to_u16(nanosecond)));
        construct_rust_wrapping_type_js_function_result(isolate, target, new_target, rust_object.p())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        one_obj: DirectHandle<Object, Handle<Object>>,
        two_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            one.p(),
            to_temporal_time(
                isolate,
                one_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_TIME_COMPARE_METHOD_NAME.p().cast()
            )
        );
        let mut two = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            two.p(),
            to_temporal_time(
                isolate,
                two_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_TIME_COMPARE_METHOD_NAME.p().cast()
            )
        );
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(PlainTime::compare(
                (*Ptr::to(&mut rt::scoped(one.wrapped_rust()).0)).deref(),
                (*Ptr::to(&mut rt::scoped(two.wrapped_rust()).0)).deref(),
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
        isolate: Ptr<Isolate>,
        temporal_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Oddball> {
        // 3. Set other to ? ToTemporalTime(other).
        let mut other = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other.p(),
            to_temporal_time(
                isolate,
                other_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_PLAIN_TIME_EQUALS_METHOD_NAME.p().cast()
            )
        );
        // Rest of the steps handled in Rust
        let equals = Ptr::to(&mut rt::scoped(temporal_time.wrapped_rust()).0)
            .arrow_mut()
            .equals((*Ptr::to(&mut rt::scoped(other.wrapped_rust()).0)).deref());
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(equals))
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_EQUALS_METHOD_NAME: rt::Const<[i8; 36]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.equals"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
    pub unsafe fn round(
        isolate: Ptr<Isolate>,
        temporal_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let temporalTime be the this value.
        // 2. Perform ? RequireInternalSlot(dateTime, [[InitializedTemporalTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<34>(ROUND_TO_MISSING.p(), AllocationType::Young)
                )
            );
        }
        let factory = isolate.factory();
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<String, Object, _, DirectHandle<String>>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::from_handle_internalized_string(factory.smallest_unit_string()), DirectHandle::from_direct_handle(param_string), just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<27>(ROUND_TO_MUST_BE_OBJECT.p(), AllocationType::Young)
                    )
                );
            }
            round_to = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(round_to_obj);
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        assign_return_on_exception!(rounding_increment.p(), get_rounding_increment_option(isolate, round_to));
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_PLAIN_TIME_ROUND_METHOD_NAME.p().cast()
            )
        );
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            round_to,
            DirectHandle::from_handle_internalized_string(factory.smallest_unit_string()),
            DefaultValue::Required,
            JS_TEMPORAL_PLAIN_TIME_ROUND_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // Rest of the steps handled in Rust
        let options = RoundingOptions {
            largest_unit: optional_3::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
            increment: optional_2::from_value_2(rounding_increment),
        };
        rt::object!(ResultPlainTime, mut rounded = Ptr::to(&mut rt::scoped(temporal_time.wrapped_rust()).0).arrow_mut().round(options));
        construct_rust_wrapping_type_result(isolate, rounded.p())
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_ROUND_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
    pub unsafe fn with(
        isolate: Ptr<Isolate>,
        temporal_time: DirectHandle<Self>,
        temporal_time_like_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. If ? IsPartialTemporalObject(temporalTimeLike) is false, throw a
        // type_error exception.
        let mut is_partial = false;
        assign_return_on_exception!(is_partial.p(), is_partial_temporal_object(isolate, temporal_time_like_obj));
        if !is_partial {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<55>(WITH_NO_PARTIAL.p(), AllocationType::Young)
                )
            );
        }
        // 4. Let partialTime be ? ToTemporalTimeRecord(temporalTimeLike, partial).
        let mut partial_time = TimeRecord::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_4!(
            partial_time.p(),
            to_temporal_time_record(
                isolate,
                cast::<JSReceiver, Object, _, _>(temporal_time_like_obj),
                JS_TEMPORAL_PLAIN_TIME_WITH_METHOD_NAME.p().cast(),
                Completeness::Partial
            )
        );
        // Intervening steps handled by Rust, but are not externally observable

        // 17. Let resolvedOptions be ? GetOptionsObject(options).
        // 18. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

        let mut overflow = ArithmeticOverflow::new();
        assign_return_on_exception!(
            overflow.p(),
            to_temporal_overflow_handle_undefined(
                isolate,
                MaybeDirectHandle::from_direct_handle_2(options_obj),
                JS_TEMPORAL_PLAIN_TIME_WITH_METHOD_NAME.p().cast()
            )
        );
        // 19. Let result be ? RegulateTime(hour, minute, second, millisecond,
        // microsecond, nanosecond, overflow).
        // *technically* this wants to use a full TimeRecord object with
        // all None fields filled from the PlainTime. However, we don't
        // actually need to do this: RegulateTime will ignore the None
        // fields and the Rust code below will handle the rest.
        let mut result = PartialTime::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_4!(result.p(), partial_time.regulate(isolate, overflow));
        // 20. Return ! CreateTemporalTime(result).
        rt::scoped!(CppGCManagedPtr<PlainTime>, t = temporal_time.wrapped_rust());
        rt::object!(ResultPlainTime, t_2 = t.arrow_mut().with(result, optional_3::from_value_2(overflow)));
        construct_rust_wrapping_type_result(isolate, t_2)
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_WITH_METHOD_NAME: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.with"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
    pub unsafe fn now_iso(
        isolate: Ptr<Isolate>,
        temporal_time_zone_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zdt = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
        move_return_on_exception!(zdt.p(), generic_temporal_now_iso(isolate, temporal_time_zone_like));
        construct_rust_wrapping_type(isolate, Ptr::to(&mut rt::scoped(zdt.to_plain_time()).0))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        item_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let mut item = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            item.p(),
            to_temporal_time(
                isolate,
                item_obj,
                MaybeDirectHandle::from_direct_handle_2(options_obj),
                JS_TEMPORAL_PLAIN_TIME_FROM_METHOD_NAME.p().cast()
            )
        );
        MaybeDirectHandle::from_direct_handle(item)
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_FROM_METHOD_NAME: rt::Const<[i8; 24]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.from"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        temporal_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
        assign_return_on_exception!(
            other_duration.p(),
            to_temporal_duration(isolate, temporal_duration_like, JS_TEMPORAL_PLAIN_TIME_ADD_METHOD_NAME.p().cast())
        );
        rt::object!(ResultPlainTime, mut added = (*Ptr::to(&mut rt::scoped(temporal_time.wrapped_rust()).0).arrow_mut()).add((*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref()));
        construct_rust_wrapping_type_result(isolate, added.p())
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_ADD_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.add"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
    pub unsafe fn subtract(
        isolate: Ptr<Isolate>,
        temporal_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
        assign_return_on_exception!(
            other_duration.p(),
            to_temporal_duration(
                isolate,
                temporal_duration_like,
                JS_TEMPORAL_PLAIN_TIME_SUBTRACT_METHOD_NAME.p().cast()
            )
        );
        rt::object!(ResultPlainTime, mut subtracted = Ptr::to(&mut rt::scoped(temporal_time.wrapped_rust()).0).arrow_mut().subtract((*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref()));
        construct_rust_wrapping_type_result(isolate, subtracted.p())
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_SUBTRACT_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.subtract"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
    pub unsafe fn until(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_plain_time(
            isolate,
            rt::MemberFn::new(
                PlainTime::until_plain
                    as unsafe fn(*mut ResultDuration, *const PlainTime, *const PlainTime, DifferenceSettings),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_TIME_UNTIL_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_UNTIL_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.until"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
    pub unsafe fn since(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_plain_time(
            isolate,
            rt::MemberFn::new(
                PlainTime::since_plain
                    as unsafe fn(*mut ResultDuration, *const PlainTime, *const PlainTime, DifferenceSettings),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_PLAIN_TIME_SINCE_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_SINCE_METHOD_NAME: rt::Const<[i8; 35]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.since"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        temporal_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p().cast())
        );
        // 5. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).

        let mut digits = Precision::new();
        assign_return_on_exception!(
            digits.p(),
            get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 8. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Unset,
            JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // 8-10 performed by Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
        };
        generic_temporal_to_string_js_temporal_plain_time(
            isolate,
            temporal_time,
            rt::MemberFn::new(
                PlainTime::to_ixdtf_string_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const PlainTime,
                        ToStringRoundingOptions,
                    ),
            ),
            rust_options,
        )
    }
}

pub static JS_TEMPORAL_PLAIN_TIME_TO_STRING_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.PlainTime.prototype.toString"));

impl JSTemporalPlainTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tojson
    pub unsafe fn to_json(isolate: Ptr<Isolate>, temporal_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_plain_time(
            isolate,
            temporal_time,
            rt::MemberFn::new(
                PlainTime::to_ixdtf_string_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const PlainTime,
                        ToStringRoundingOptions,
                    ),
            ),
            *TO_STRING_AUTO.p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
    pub unsafe fn to_locale_string(
        isolate: Ptr<Isolate>,
        temporal_time: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sup-temporal.plaintime.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::from_direct_handle_js_temporal_plain_time(temporal_time),
            locales,
            options,
            RequiredOption::Time,
            DefaultsOption::Time,
            c"Temporal.PlainTime.prototype.toLocaleString".p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaldate
    /// https://tc39.es/proposal-temporal/#sec-temporal-handledatetimetemporaltime
    pub unsafe fn get_epoch_milliseconds_for_utc(&self, isolate: Ptr<Isolate>) -> Maybe<isize> {
        extract_rust_result(
            isolate,
            Ptr::to(&mut Ptr::to(&mut rt::scoped(self.wrapped_rust()).0).arrow_mut().epoch_ms_for_utc()),
        )
    }
}

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        epoch_nanoseconds_obj: DirectHandle<Object, Handle<Object>>,
        time_zone_like: DirectHandle<Object, Handle<Object>>,
        calendar_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, throw a TypeError exception.
        if is_undefined(new_target.deref_heap_object()) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"Temporal.ZonedDateTime".p(), AllocationType::Young)
                )
            );
        }
        // 2. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = <DirectHandle<BigInt>>::new();
        assign_return_on_exception!(
            epoch_nanoseconds.p(),
            BigInt::from_object_direct_handle(isolate, epoch_nanoseconds_obj)
        );
        // 3. If IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // range_error exception.
        let mut ns = rt::room!(I128Nanoseconds);
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_4!(ns.p(), get_i128_from_bigint(isolate, epoch_nanoseconds));
        // 4. If timeZone is not a String, throw a TypeError exception.
        if !is_string(time_zone_like.deref_object()) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<25>(
                        Ptr::new(rt::literal(b"Time zone must be string\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let tz_str = cast::<String, Object, _, DirectHandle<String>>(time_zone_like);
        rt::object!(string, tz_stdstr = tz_str.to_std_string());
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
        move_return_on_exception_2!(
            time_zone.p(),
            extract_rust_result_time_zone(
                isolate,
                Ptr::to(&mut TimeZone::try_from_identifier_str_with_provider(
                    tz_stdstr.to_basic_string_view(),
                    time_zone_provider()
                ))
            )
        );
        // 8. If calendar is undefined, set calendar to "iso8601".
        let mut calendar = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        // We pre-parsed "iso8601" so we can do steps 9 and 10 in a branch
        if !is_undefined_object(calendar_like.deref_object()) {
            // 9. If calendar is not a String, throw a TypeError exception.
            if !is_string(calendar_like.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<25>(CALENDAR_MUST_BE_STRING.p(), AllocationType::Young)
                    )
                );
            }
            // 10. Set calendar to ? CanonicalizeCalendar(calendar).
            if !canonicalize_calendar(isolate, cast::<String, Object, _, _>(calendar_like)).to(calendar.p()) {
                return MaybeDirectHandle::<Self>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE);
            }
        }
        // 11. Return ? CreateTemporalZonedDateTime(epochNanoseconds, timeZone,
        // calendar, new_target).
        rt::object!(
            ResultZonedDateTime,
            t = ZonedDateTime::try_new_with_provider(ns, calendar, time_zone, time_zone_provider())
        );
        construct_rust_wrapping_type_js_function_result(isolate, target, new_target, t)
    }

    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
    pub unsafe fn hours_in_day(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Number> {
        let mut hours = 0.0f64;
        assign_return_on_exception!(
            hours.p(),
            extract_rust_result(
                isolate,
                Ptr::to(
                    &mut Ptr::to(&mut rt::scoped(zoned_date_time.wrapped_rust()).0)
                        .arrow_mut()
                        .hours_in_day_with_provider(time_zone_provider())
                )
            )
        );
        MaybeDirectHandle::from_handle::<Number, _>(isolate.factory().new_number_young(hours))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
    pub unsafe fn from(
        isolate: Ptr<Isolate>,
        item_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        to_temporal_zoned_date_time(
            isolate,
            item_obj,
            MaybeDirectHandle::from_direct_handle_2(options_obj),
            JS_TEMPORAL_ZONED_DATE_TIME_FROM_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_FROM_METHOD_NAME: rt::Const<[i8; 28]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.from"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        one_obj: DirectHandle<Object, Handle<Object>>,
        two_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            one.p(),
            to_temporal_zoned_date_time(
                isolate,
                one_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_ZONED_DATE_TIME_COMPARE_METHOD_NAME.p().cast()
            )
        );
        let mut two = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            two.p(),
            to_temporal_zoned_date_time(
                isolate,
                two_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_ZONED_DATE_TIME_COMPARE_METHOD_NAME.p().cast()
            )
        );
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(
                Ptr::to(&mut rt::scoped(one.wrapped_rust()).0)
                    .arrow_mut()
                    .compare_instant((*Ptr::to(&mut rt::scoped(two.wrapped_rust()).0)).deref()) as i32,
            ),
            isolate,
        ))
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_COMPARE_METHOD_NAME: rt::Const<[i8; 31]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.compare"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
    pub unsafe fn equals(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        other_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Oddball> {
        // 3. Set other to ? ToTemporalZonedDateTime(other).
        let mut other = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other.p(),
            to_temporal_zoned_date_time(
                isolate,
                other_obj,
                MaybeDirectHandle::new(),
                JS_TEMPORAL_ZONED_DATE_TIME_EQUALS_METHOD_NAME.p().cast()
            )
        );
        // Rest of the steps handled in Rust.
        let mut result = Ptr::to(&mut rt::scoped(zoned_date_time.wrapped_rust()).0)
            .arrow_mut()
            .equals_with_provider((*Ptr::to(&mut rt::scoped(other.wrapped_rust()).0)).deref(), time_zone_provider());
        let mut equals = false;
        assign_return_on_exception!(
            equals.p(),
            extract_rust_result::<_, _, UnionTriviallyAvailable_3<1, Err<TemporalError>, 2>>(isolate, result.p())
        );
        MaybeDirectHandle::from_handle::<Boolean, _>(isolate.factory().to_boolean(equals))
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_EQUALS_METHOD_NAME: rt::Const<[i8; 40]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.equals"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
    pub unsafe fn with(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        temporal_zoned_date_time_like_obj: DirectHandle<Object, Handle<Object>>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        generic_with_js_temporal_zoned_date_time(
            isolate,
            zoned_date_time,
            temporal_zoned_date_time_like_obj,
            options_obj,
            flags::bitor(flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS), calendar_fields_flag::OFFSET),
            JS_TEMPORAL_ZONED_DATE_TIME_WITH_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_WITH_METHOD_NAME: rt::Const<[i8; 38]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.with"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
    pub unsafe fn with_calendar(
        isolate: Ptr<Isolate>,
        temporal_date: DirectHandle<Self>,
        calendar_id: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let calendar be ? ToTemporalCalendarIdentifier(calendarLike).
        let mut calendar_kind = AnyCalendarKind::new();
        assign_return_on_exception!(calendar_kind.p(), to_temporal_calendar_identifier(isolate, calendar_id));
        // Rest of the steps handled in Rust
        construct_rust_wrapping_type(
            isolate,
            Ptr::to(
                &mut rt::scoped(
                    Ptr::to(&mut rt::scoped(temporal_date.wrapped_rust()).0).arrow_mut().with_calendar(calendar_kind),
                )
                .0,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
    pub unsafe fn with_plain_time(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        plain_time_like: DirectHandle<Object, Handle<Object>>,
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

        let mut plain_time_obj = <DirectHandle<JSTemporalPlainTime>>::new();
        rt::scoped!(CppGCManagedPtr<PlainTime>, plain_time = CppGCManagedPtr::<PlainTime>::new());
        // 6. If plainTimeLike is undefined, then
        if is_undefined_object(plain_time_like.deref_object()) {
            // a. Let epochNs be ? GetStartOfDay(timeZone, isoDateTime.[[ISODate]]).

            // (handled later in Rust, there are no steps between this and the Rust
            // call. Rust handles this by detecting a null time argument)

            // 7. Else,
        } else {
            // a. Let plainTime be ? ToTemporalTime(plainTimeLike).

            assign_return_on_exception!(
                plain_time_obj.p(),
                to_temporal_time(
                    isolate,
                    plain_time_like,
                    MaybeDirectHandle::new(),
                    JS_TEMPORAL_ZONED_DATE_TIME_WITH_PLAIN_TIME_METHOD_NAME.p().cast()
                )
            );
            plain_time.assign_move(Ptr::to(&mut rt::scoped(plain_time_obj.wrapped_rust()).0));
            // b. Let resultISODateTime be
            // CombineISODateAndTimeRecord(isoDateTime.[[ISODate]], plainTime.[[Time]]).
            // c. Let epochNs be ? GetEpochNanosecondsFor(timeZone, resultISODateTime,
            // compatible).

            // (handled later in Rust, there are no steps between this and the Rust
            // call)
        }
        // Rest of the steps handled in Rust.

        rt::scoped!(CppGCManagedPtr<ZonedDateTime>, t = zoned_date_time.wrapped_rust());
        rt::object!(
            ResultZonedDateTime,
            t_2 = t.arrow_mut().with_plain_time_and_provider(plain_time.raw(), time_zone_provider())
        );
        construct_rust_wrapping_type_result(isolate, t_2)
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_WITH_PLAIN_TIME_METHOD_NAME: rt::Const<[i8; 47]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.withPlainTime"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
    pub unsafe fn with_time_zone(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        time_zone_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(timeZoneLike).
        let mut time_zone = rt::room!(TimeZone);
        move_return_on_exception_2!(time_zone.p(), to_temporal_time_zone_identifier(isolate, time_zone_like));
        // 4. Return ! CreateTemporalZonedDateTime(zonedDateTime.[[EpochNanoseconds]],
        // timeZone, zonedDateTime.[[Calendar]]).
        rt::scoped!(CppGCManagedPtr<ZonedDateTime>, t = zoned_date_time.wrapped_rust());
        rt::object!(
            ResultZonedDateTime,
            t_2 = t.arrow_mut().with_timezone_with_provider(time_zone, time_zone_provider())
        );
        construct_rust_wrapping_type_result(isolate, t_2)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Let resolvedOptions be ?GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p().cast())
        );
        // 5. Let showCalendar be ?GetTemporalShowCalendarNameOption(resolvedOptions).
        let mut show_calendar = DisplayCalendar::new();
        assign_return_on_exception!(
            show_calendar.p(),
            get_temporal_show_calendar_name_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 6. Let digits be ?GetTemporalFractionalSecondDigitsOption(resolvedOptions).
        let mut digits = Precision::new();
        assign_return_on_exception!(
            digits.p(),
            get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 7. Let showOffset be ? GetTemporalShowOffsetOption(resolvedOptions)..
        let mut show_offset = DisplayOffset::new();
        assign_return_on_exception!(
            show_offset.p(),
            get_temporal_show_offset_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 8. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).
        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Unset,
            JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Let showTimeZone be
        // ? get_temporal_show_time_zone_name_option(resolvedOptions).
        let mut show_tz = DisplayTimeZone::new();
        assign_return_on_exception!(
            show_tz.p(),
            get_temporal_show_time_zone_name_option(
                isolate,
                options,
                JS_TEMPORAL_ZONED_DATE_TIME_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 11. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // 12. If smallestUnit is hour, throw a RangeError exception.
        if eq_value_unit_value(smallest_unit.p(), Ptr::to(&mut Unit::HOUR)) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<29>(
                        Ptr::new(rt::literal(b"smallestUnit cannot be Hour.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        // Rest of the steps handled in Rust
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
        };
        generic_temporal_to_string_js_temporal_zoned_date_time_display_offset(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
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
    pub unsafe fn to_json(isolate: Ptr<Isolate>, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_zoned_date_time_display_offset_value(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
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
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sub-temporal.zoneddatetime.prototype.tolocalestring
        JSDateTimeFormat::temporal_zoned_date_time_to_locale_string(
            isolate,
            <DirectHandle<JSReceiver>>::from_direct_handle_js_temporal_zoned_date_time(zoned_date_time),
            locales,
            options,
            c"Temporal.ZonedDateTime.prototype.toLocaleString".p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
    pub unsafe fn now_iso(
        isolate: Ptr<Isolate>,
        temporal_time_zone_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zdt = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
        move_return_on_exception!(zdt.p(), generic_temporal_now_iso(isolate, temporal_time_zone_like));
        construct_rust_wrapping_type(isolate, zdt.p())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
    pub unsafe fn round(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let zonedDateTime be the this value.
        // 2. Perform ? RequireInternalSlot(zonedDateTime,
        // [[InitializedTemporalZonedDateTime]]).

        // (handled by type system)

        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<34>(ROUND_TO_MISSING.p(), AllocationType::Young)
                )
            );
        }
        let factory = isolate.factory();
        // 4. If roundTo is a String, then
        let round_to: DirectHandle<JSReceiver>;
        if is_string(round_to_obj.deref_object()) {
            // a. Let paramString be roundTo.
            let param_string = cast::<String, Object, _, DirectHandle<String>>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
            // c. c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::from_handle_internalized_string(factory.smallest_unit_string()), DirectHandle::from_direct_handle(param_string), just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 5. Else,
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(round_to_obj.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate
                            .factory()
                            .new_string_from_static_chars::<27>(ROUND_TO_MUST_BE_OBJECT.p(), AllocationType::Young)
                    )
                );
            }
            round_to = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(round_to_obj);
        }
        // 6. NOTE: (...)

        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).

        let mut rounding_increment: u32 = 0;
        assign_return_on_exception!(rounding_increment.p(), get_rounding_increment_option(isolate, round_to));
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_ZONED_DATE_TIME_ROUND_METHOD_NAME.p().cast()
            )
        );
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            round_to,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Required,
            JS_TEMPORAL_ZONED_DATE_TIME_ROUND_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time, « day »).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_value_5(Unit::DAY)
        ));
        // Rest of the steps handled in Rust

        let options = RoundingOptions {
            largest_unit: optional_3::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
            increment: optional_2::from_value_2(rounding_increment),
        };
        rt::object!(ResultZonedDateTime, mut rounded = Ptr::to(&mut rt::scoped(zoned_date_time.wrapped_rust()).0).arrow_mut().round_with_provider(options, time_zone_provider()));
        construct_rust_wrapping_type_result(isolate, rounded.p())
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_ROUND_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.PlainDateTime.prototype.round"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToZonedDateTime(add, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::add_with_provider_plain
                    as unsafe fn(
                        *mut ResultZonedDateTime,
                        *const ZonedDateTime,
                        *const Duration,
                        usize,
                        *const Provider,
                    ),
            ),
            zoned_date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_ZONED_DATE_TIME_ADD_METHOD_NAME.p().cast(),
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_ADD_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.add"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
    pub unsafe fn subtract(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 3. Return ? AddDurationToZonedDateTime(subtract, temporalDate,
        // temporalDurationLike, options).
        add_duration_to_generic_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::subtract_with_provider_plain
                    as unsafe fn(
                        *mut ResultZonedDateTime,
                        *const ZonedDateTime,
                        *const Duration,
                        usize,
                        *const Provider,
                    ),
            ),
            zoned_date_time,
            temporal_duration_like,
            options,
            JS_TEMPORAL_ZONED_DATE_TIME_SUBTRACT_METHOD_NAME.p().cast(),
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_SUBTRACT_METHOD_NAME: rt::Const<[i8; 42]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.subtract"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
    pub unsafe fn until(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::until_with_provider_plain
                    as unsafe fn(
                        *mut ResultDuration,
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
            JS_TEMPORAL_ZONED_DATE_TIME_UNTIL_METHOD_NAME.p().cast(),
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_UNTIL_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.since"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
    pub unsafe fn since(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_zoned_date_time(
            isolate,
            rt::MemberFn::new(
                ZonedDateTime::since_with_provider_plain
                    as unsafe fn(
                        *mut ResultDuration,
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
            JS_TEMPORAL_ZONED_DATE_TIME_SINCE_METHOD_NAME.p().cast(),
            time_zone_provider(),
        )
    }
}

pub static JS_TEMPORAL_ZONED_DATE_TIME_SINCE_METHOD_NAME: rt::Const<[i8; 39]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.since"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.now.instant
    pub unsafe fn now(isolate: Ptr<Isolate>) -> MaybeDirectHandle<Self> {
        let ns = system_utc_epoch_nanoseconds(isolate);
        rt::object!(ResultInstant, t = Instant::try_new(ns));
        construct_rust_wrapping_type_result(isolate, t)
    }
}

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.offsetnanoseconds
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
    pub unsafe fn offset_nanoseconds(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<Object> {
        let offset_ns = Ptr::to(&mut rt::scoped(zoned_date_time.wrapped_rust()).0).arrow_mut().offset_nanoseconds();
        MaybeDirectHandle::from_direct_handle_number(isolate.factory().new_number_from_int64(offset_ns))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.epochnanoseconds
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
    pub unsafe fn epoch_nanoseconds(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<BigInt> {
        i128_to_bigint(
            isolate,
            Ptr::to(&mut rt::scoped(zoned_date_time.wrapped_rust()).0).arrow_mut().epoch_nanoseconds(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.timezoneid
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
    pub unsafe fn time_zone_id(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<String> {
        rt::scoped!(string, id = string::new());
        if {
            rt::scoped!(CppGCManagedPtr<ZonedDateTime>, t = zoned_date_time.wrapped_rust());
            rt::object!(result<string, TemporalError, VariantString>, t_2 = t.arrow_mut().timezone().identifier_with_provider(time_zone_provider()));
            rt::object!(Maybe<string>, t_3 = extract_rust_result_string(isolate, t_2));
            !t_3.move_to(id.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_string(id.to_basic_string_view());
        MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.offset
    /// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
    pub unsafe fn offset(isolate: Ptr<Isolate>, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        rt::scoped!(string, offset = string::new());
        if {
            rt::scoped!(CppGCManagedPtr<ZonedDateTime>, t = zoned_date_time.wrapped_rust());
            rt::object!(result<string, TemporalError, VariantString>, t_2 = (*t.arrow_mut()).offset());
            rt::object!(Maybe<string>, t_3 = extract_rust_result_string(isolate, t_2));
            !t_3.move_to(offset.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        builder.append_string(offset.to_basic_string_view());
        MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
    pub unsafe fn start_of_day(isolate: Ptr<Isolate>, zoned_date_time: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        rt::scoped!(CppGCManagedPtr<ZonedDateTime>, t = zoned_date_time.wrapped_rust());
        rt::object!(ResultZonedDateTime, t_2 = t.arrow_mut().start_of_day_with_provider(time_zone_provider()));
        construct_rust_wrapping_type_result(isolate, t_2)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
    pub unsafe fn get_time_zone_transition(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
        direction_param_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Union<Self, Null>> {
        // 4. If directionParam is undefined, throw a TypeError exception.
        if is_undefined_object(direction_param_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<36>(
                        Ptr::new(rt::literal(b"Must specify a direction parameter.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        // 3. If roundTo is undefined, then

        let factory = isolate.factory();
        // 5. If directionParam is a String, then
        let direction_param: DirectHandle<JSReceiver>;
        if is_string(direction_param_obj.deref_object()) {
            // a. a. Let paramString be directionParam.
            let param_string = cast::<String, Object, _, DirectHandle<String>>(direction_param_obj);
            //  b. Set directionParam to OrdinaryObjectCreate(null).
            direction_param =
                <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
            // TODO(manishearth) Ideally we don't have to perform this allocation
            // c. Perform ! CreateDataPropertyOrThrow(directionParam, "direction",
            // paramString).
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, direction_param, DirectHandle::from_handle_internalized_string(factory.direction_string()), DirectHandle::from_direct_handle(param_string), just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, direction_param, factory->direction_string(), param_string, Just(kThrowOnError)) .FromJust()");
            // 6. Else,
        } else {
            // a. Set directionParam to ? GetOptionsObject(directionParam).
            // We have already checked for undefined, we can hoist the JSReceiver
            // check out and just cast
            if !is_js_receiver(direction_param_obj.deref_object()) {
                throw_new_error!(
                    isolate,
                    new_type_error_with_args_string_handle(
                        MessageTemplate::Temporal,
                        isolate.factory().new_string_from_static_chars::<41>(
                            Ptr::new(rt::literal(b"directionParam must be object or string.\0")),
                            AllocationType::Young
                        )
                    )
                );
            }
            direction_param = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(direction_param_obj);
        }
        // 7. Let direction be ? GetDirectionOption(directionParam).
        let mut dir = TransitionDirection::new();
        assign_return_on_exception!(
            dir.p(),
            get_direction_option(isolate, direction_param, GET_TIME_ZONE_TRANSITION_METHOD_NAME.p().cast())
        );
        // Steps 8-10 handled in Rust.
        rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zdt = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
        if {
            rt::temp!(t, CppGCManagedPtr<ZonedDateTime>);
            *t.p().m() = zoned_date_time.wrapped_rust();
            rt::temp!(t_2, ResultZonedDateTime);
            t.live().arrow_mut().get_time_zone_transition_with_provider(t_2.p(), dir, time_zone_provider());
            rt::scoped!(
                Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>,
                t_3 = extract_rust_result_unique_ptr::<ZonedDateTime>(isolate, t_2.live())
            );
            !t_3.move_to(zdt.p())
        } {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 11. If transition is null, return null.
        if !zdt.to_bool() {
            return MaybeDirectHandle::from_handle::<Null, _>(isolate.factory().null_value());
        }
        MaybeDirectHandle::from_maybe_direct_handle(construct_rust_wrapping_type::<Self, _>(isolate, zdt.p()))
    }
}

pub static GET_TIME_ZONE_TRANSITION_METHOD_NAME: rt::Const<[i8; 55]> =
    rt::Const::new(rt::chars(b"Temporal.ZonedDateTime.prototype.getTimeZoneTransition"));

impl JSTemporalZonedDateTime {
    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
    pub unsafe fn to_instant(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalInstant> {
        generic_to_temporal_method_val(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_instant_plain
                    as unsafe fn(*const ZonedDateTime) -> unique_ptr<Instant, default_delete<Instant>>,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
    pub unsafe fn to_plain_date(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDate> {
        generic_to_temporal_method_val(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_plain_date_plain
                    as unsafe fn(*const ZonedDateTime) -> unique_ptr<PlainDate, default_delete<PlainDate>>,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
    pub unsafe fn to_plain_time(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainTime> {
        generic_to_temporal_method_val(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_plain_time_plain
                    as unsafe fn(*const ZonedDateTime) -> unique_ptr<PlainTime, default_delete<PlainTime>>,
            ),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
    pub unsafe fn to_plain_date_time(
        isolate: Ptr<Isolate>,
        zoned_date_time: DirectHandle<Self>,
    ) -> MaybeDirectHandle<JSTemporalPlainDateTime> {
        generic_to_temporal_method_val(
            isolate,
            zoned_date_time,
            rt::MemberFn::new(
                ZonedDateTime::to_plain_datetime_plain
                    as unsafe fn(*const ZonedDateTime) -> unique_ptr<PlainDateTime, default_delete<PlainDateTime>>,
            ),
        )
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-createtemporalinstant
/// https://tc39.es/proposal-temporal/#sec-temporal-createtemporalinstant, but
/// this also performs the validity check
pub unsafe fn create_temporal_instant_with_validity_check_js_function(
    isolate: Ptr<Isolate>,
    target: DirectHandle<JSFunction>,
    new_target: DirectHandle<HeapObject>,
    epoch_nanoseconds: DirectHandle<BigInt>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let mut ns = rt::room!(I128Nanoseconds);
    // DCHECK((isolate)->has_exception());
    assign_return_on_exception_4!(ns.p(), get_i128_from_bigint(isolate, epoch_nanoseconds));
    rt::object!(ResultInstant, t = Instant::try_new(ns));
    construct_rust_wrapping_type_js_function_result(isolate, target, new_target, t)
}

pub unsafe fn create_temporal_instant_with_validity_check(
    isolate: Ptr<Isolate>,
    epoch_nanoseconds: DirectHandle<BigInt>,
) -> MaybeDirectHandle<JSTemporalInstant> {
    let ctor = JSTemporalInstant::get_constructor_target(isolate);
    create_temporal_instant_with_validity_check_js_function(
        isolate,
        ctor,
        DirectHandle::from_direct_handle_js_function(ctor),
        epoch_nanoseconds,
    )
}

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal-instant-constructor
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant
    pub unsafe fn constructor(
        isolate: Ptr<Isolate>,
        target: DirectHandle<JSFunction>,
        new_target: DirectHandle<HeapObject>,
        epoch_nanoseconds_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. If NewTarget is undefined, then
        if is_undefined(new_target.deref_heap_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::MethodInvokedOnWrongType,
                    isolate.factory().new_string_from_ascii_checked(c"Temporal.Instant".p(), AllocationType::Young)
                )
            );
        }
        // 2. Let epochNanoseconds be ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = <DirectHandle<BigInt>>::new();
        assign_return_on_exception!(
            epoch_nanoseconds.p(),
            BigInt::from_object_direct_handle(isolate, epoch_nanoseconds_obj)
        );
        create_temporal_instant_with_validity_check_js_function(isolate, target, new_target, epoch_nanoseconds)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.from
    pub unsafe fn from(isolate: Ptr<Isolate>, item: DirectHandle<Object, Handle<Object>>) -> MaybeDirectHandle<Self> {
        let mut item_instant = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            item_instant.p(),
            to_temporal_instant(isolate, item, JS_TEMPORAL_INSTANT_FROM_METHOD_NAME.p().cast())
        );
        MaybeDirectHandle::from_direct_handle(item_instant)
    }
}

pub static JS_TEMPORAL_INSTANT_FROM_METHOD_NAME: rt::Const<[i8; 22]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.from"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
    pub unsafe fn from_epoch_milliseconds(
        isolate: Ptr<Isolate>,
        epoch_milliseconds: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Let number be ? ToNumber(epochMilliseconds).
        let mut number = DirectHandle::<Number, Handle<Number>>::new();
        // DCHECK((isolate)->has_exception());
        assign_return_on_exception_6!(number.p(), Object::to_number_object_direct_handle(isolate, epoch_milliseconds));
        let ms = Object::number_value(number.deref());
        // 2. Set epochMilliseconds to ?NumberToBigInt(epochMilliseconds).
        //
        // Instead of allocating a BigInt, we perform the necessary check from
        // NumberToBigInt and cast:
        //
        // (NumberToBigInt) 1. If number is not an integral Number, throw a range_error
        // exception.
        if !isfinite_f64(ms)
            || !is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                _,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(ms)
            || rt::math::nearbyint(ms) != ms
        {
            throw_new_error!(
                isolate,
                new_range_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<25>(
                        Ptr::new(rt::literal(b"Expected finite integer.\0")),
                        AllocationType::Young
                    )
                )
            );
        }
        let ms_int: isize = rt::f64_to_isize(ms);
        // 3. Let epochNanoseconds be epochMilliseconds × ℤ(10**6).
        // 4. If IsValidEpochNanoseconds(epochNanoseconds) is false, throw a
        // range_error exception.
        //
        // (Rest of the steps handled by Rust)

        rt::object!(ResultInstant, t = Instant::from_epoch_milliseconds(ms_int));
        construct_rust_wrapping_type_result(isolate, t)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
    pub unsafe fn from_epoch_nanoseconds(
        isolate: Ptr<Isolate>,
        epoch_nanoseconds_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        // 1. Set epochNanoseconds to ? ToBigInt(epochNanoseconds).
        let mut epoch_nanoseconds = <DirectHandle<BigInt>>::new();
        assign_return_on_exception!(
            epoch_nanoseconds.p(),
            BigInt::from_object_direct_handle(isolate, epoch_nanoseconds_obj)
        );
        // Rest of the steps handled by create_temporal_instant_with_validity_check

        create_temporal_instant_with_validity_check(isolate, epoch_nanoseconds)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        one_obj: DirectHandle<Object, Handle<Object>>,
        two_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Smi> {
        let mut one = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            one.p(),
            to_temporal_instant(isolate, one_obj, JS_TEMPORAL_INSTANT_COMPARE_METHOD_NAME.p().cast())
        );
        let mut two = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            two.p(),
            to_temporal_instant(isolate, two_obj, JS_TEMPORAL_INSTANT_COMPARE_METHOD_NAME.p().cast())
        );
        MaybeDirectHandle::from_direct_handle_2(direct_handle_tagged::<Smi, _, Handle<Smi>>(
            Smi::from_int(
                Ptr::to(&mut rt::scoped(one.wrapped_rust()).0)
                    .arrow_mut()
                    .compare((*Ptr::to(&mut rt::scoped(two.wrapped_rust()).0)).deref()) as i32,
            ),
            isolate,
        ))
    }
}

pub static JS_TEMPORAL_INSTANT_COMPARE_METHOD_NAME: rt::Const<[i8; 25]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.compare"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
    pub unsafe fn equals(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Oddball> {
        let mut other = <DirectHandle<Self>>::new();
        assign_return_on_exception!(
            other.p(),
            to_temporal_instant(isolate, other_obj, JS_TEMPORAL_INSTANT_EQUALS_METHOD_NAME.p().cast())
        );
        let this_ns = Ptr::to(&mut rt::scoped(handle.wrapped_rust()).0).arrow_mut().epoch_nanoseconds();
        let other_ns = Ptr::to(&mut rt::scoped(other.wrapped_rust()).0).arrow_mut().epoch_nanoseconds();
        // equals() isn't exposed over FFI, but it's easy enough to do here
        // in the future we can use https://github.com/boa-dev/temporal/pull/311
        MaybeDirectHandle::from_handle::<Boolean, _>(
            isolate.factory().to_boolean(this_ns.high == other_ns.high && this_ns.low == other_ns.low),
        )
    }
}

pub static JS_TEMPORAL_INSTANT_EQUALS_METHOD_NAME: rt::Const<[i8; 34]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.equals"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
    pub unsafe fn round(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        round_to_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let factory = isolate.factory();
        // 1. Let instant be the this value.
        // 2. Perform ? RequireInternalSlot(instant, [[InitializedTemporalInstant]]).
        // 3. If roundTo is undefined, then
        if is_undefined_object(round_to_obj.deref_object()) {
            // a. Throw a TypeError exception.
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    isolate.factory().new_string_from_static_chars::<34>(ROUND_TO_MISSING.p(), AllocationType::Young)
                )
            );
        }
        let mut round_to = <DirectHandle<JSReceiver>>::new();
        // 4. If Type(roundTo) is String, then
        if is_string(round_to_obj.deref_object()) {
            // TODO(415359720) This could be done more efficiently, if we had better
            // get_string_option APIs
            // a. Let paramString be roundTo.
            let param_string = cast::<String, Object, _, DirectHandle<String>>(round_to_obj);
            // b. Set roundTo to ! OrdinaryObjectCreate(null).
            round_to = <DirectHandle<JSReceiver>>::from_handle_js_object(factory.new_js_object_with_null_proto());
            // c. Perform ! CreateDataPropertyOrThrow(roundTo, "smallestUnit",
            // paramString).
            check!(Ptr::to(&mut JSReceiver::create_data_property(isolate, round_to, DirectHandle::from_handle_internalized_string(factory.smallest_unit_string()), DirectHandle::from_direct_handle(param_string), just(ShouldThrow::ThrowOnError))).from_just_move(), c"JSReceiver::CreateDataProperty(isolate, round_to, factory->smallestUnit_string(), param_string, Just(kThrowOnError)) .FromJust()");
        } else {
            // a. Set roundTo to ? GetOptionsObject(roundTo).
            assign_return_on_exception!(
                round_to.p(),
                get_options_object(isolate, round_to_obj, JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME.p().cast())
            );
        }
        // 7. Let roundingIncrement be ? GetRoundingIncrementOption(roundTo).
        let mut rounding_increment: u32 = 0;
        assign_return_on_exception!(rounding_increment.p(), get_rounding_increment_option(isolate, round_to));
        // 8. Let roundingMode be ? GetRoundingModeOption(roundTo, half-expand).
        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                round_to,
                RoundingMode::from_rounding_mode_value(RoundingMode::HALF_EXPAND),
                JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME.p().cast()
            )
        );
        // 9. Let smallestUnit be ? GetTemporalUnitValuedOption(roundTo,
        // "smallestUnit", required).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            round_to,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Required,
            JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 10. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        let options = RoundingOptions {
            largest_unit: optional_3::from_nullopt_t(NULLOPT),
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
            increment: optional_2::from_value_2(rounding_increment),
        };
        rt::object!(ResultInstant, mut rounded = Ptr::to(&mut rt::scoped(handle.wrapped_rust()).0).arrow_mut().round(options));
        construct_rust_wrapping_type_result(isolate, rounded.p())
    }
}

pub static JS_TEMPORAL_INSTANT_ROUND_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.round"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochmilliseconds
    pub unsafe fn epoch_milliseconds(isolate: Ptr<Isolate>, handle: DirectHandle<Self>) -> MaybeDirectHandle<Number> {
        let ms = Ptr::to(&mut rt::scoped(handle.wrapped_rust()).0).arrow_mut().epoch_milliseconds();
        MaybeDirectHandle::from_direct_handle_2(isolate.factory().new_number_from_int64(ms))
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.epochnanoseconds
    pub unsafe fn epoch_nanoseconds(isolate: Ptr<Isolate>, handle: DirectHandle<Self>) -> MaybeDirectHandle<BigInt> {
        i128_to_bigint(isolate, Ptr::to(&mut rt::scoped(handle.wrapped_rust()).0).arrow_mut().epoch_nanoseconds())
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
    pub unsafe fn to_zoned_date_time_iso(
        isolate: Ptr<Isolate>,
        instant: DirectHandle<Self>,
        time_zone_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalZonedDateTime> {
        // 3. Let timeZone be ? ToTemporalTimeZoneIdentifier(temporalTimeZoneLike).
        let mut time_zone = rt::room!(TimeZone);
        move_return_on_exception_2!(time_zone.p(), to_temporal_time_zone_identifier(isolate, time_zone_obj));
        rt::scoped!(CppGCManagedPtr<Instant>, t = instant.wrapped_rust());
        rt::object!(
            ResultZonedDateTime,
            t_2 = t.arrow_mut().to_zoned_date_time_iso_with_provider(time_zone, time_zone_provider())
        );
        construct_rust_wrapping_type_result(isolate, t_2)
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
    pub unsafe fn to_string(
        isolate: Ptr<Isolate>,
        instant: DirectHandle<Self>,
        options_obj: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // 3. Set options to ? GetOptionsObject(options).
        let mut options = <DirectHandle<JSReceiver>>::new();
        assign_return_on_exception!(
            options.p(),
            get_options_object(isolate, options_obj, JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p().cast())
        );
        // 5. Let digits be ?
        // get_temporal_fractional_second_digits_option(resolvedOptions).

        let mut digits = Precision::new();
        assign_return_on_exception!(
            digits.p(),
            get_temporal_fractional_second_digits_option(
                isolate,
                options,
                JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 6. Let roundingMode be ? GetRoundingModeOption(resolvedOptions, trunc).

        let mut rounding_mode = RoundingMode::new();
        assign_return_on_exception!(
            rounding_mode.p(),
            get_rounding_mode_option(
                isolate,
                options,
                RoundingMode::from_rounding_mode_value(RoundingMode::TRUNC),
                JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p().cast()
            )
        );
        // 7. Let smallestUnit be ? GetTemporalUnitValuedOption(resolvedOptions,
        // "smallestUnit", unset).
        let mut smallest_unit = optional_3::<Unit>::new();
        if !get_temporal_unit_valued_option(
            isolate,
            options,
            DirectHandle::from_handle_internalized_string(isolate.factory().smallest_unit_string()),
            DefaultValue::Unset,
            JS_TEMPORAL_INSTANT_TO_STRING_METHOD_NAME.p().cast(),
        )
        .to_unit(smallest_unit.p())
        {
            rt::dcheck!(isolate.has_exception());
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        // 8. Let timeZone be ? Get(resolvedOptions, "timeZone").
        let mut time_zone = DirectHandle::<Object, Handle<Object>>::new();
        //  Let val be ? Get(temporalDurationLike, fieldName).
        assign_return_on_exception_2!(
            time_zone.p(),
            JSReceiver::get_property(
                isolate,
                options,
                DirectHandle::from_handle_internalized_string(isolate.factory().time_zone_string())
            )
        );
        // 9. Perform ? ValidateTemporalUnitValue(smallestUnit, time).
        return_on_exception!(validate_temporal_unit_value(
            isolate,
            smallest_unit,
            UnitGroup::Time,
            optional_3::from_nullopt_t(NULLOPT)
        ));
        // 10. If smallestUnit is hour, throw a RangeError exception.
        if eq_value_unit_value(smallest_unit.p(), Ptr::to(&mut Unit::HOUR)) {
            throw_new_error!(
                isolate,
                new_range_error_with_args_internalized_string(
                    MessageTemplate::PropertyValueOutOfRange,
                    isolate.factory().smallest_unit_string()
                )
            );
        }
        let tz_for_passing = optional_3::<TimeZone>::new();
        // 11. If timeZone is not undefined, then
        if !is_undefined_object(time_zone.deref_object()) {
            let mut rust_time_zone = rt::room!(TimeZone);
            // a. Set timeZone to ? ToTemporalTimeZoneIdentifier(timeZone).
            move_return_on_exception_2!(rust_time_zone.p(), to_temporal_time_zone_identifier(isolate, time_zone));
            tz_for_passing.assign_value_4::<Ptr<TimeZone>>(rust_time_zone.p());
        }
        let rust_options = ToStringRoundingOptions {
            precision: digits,
            smallest_unit,
            rounding_mode: optional_3::from_value_2(rounding_mode),
        };
        generic_temporal_to_string_js_temporal_instant_time_zone(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const Instant,
                        optional_3<TimeZone>,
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
    pub unsafe fn to_json(isolate: Ptr<Isolate>, instant: DirectHandle<Self>) -> MaybeDirectHandle<String> {
        generic_temporal_to_string_js_temporal_instant_nullopt_t(
            isolate,
            instant,
            rt::MemberFn::new(
                Instant::to_ixdtf_string_with_provider_plain
                    as unsafe fn(
                        *mut result<string, TemporalError, VariantString>,
                        *const Instant,
                        optional_3<TimeZone>,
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
        isolate: Ptr<Isolate>,
        instant: DirectHandle<Self>,
        locales: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<String> {
        // https://tc39.es/proposal-temporal/#sub-temporal.instant.prototype.tolocalestring
        JSDateTimeFormat::temporal_to_locale_string(
            isolate,
            DirectHandle::from_direct_handle_js_temporal_instant(instant),
            locales,
            options,
            RequiredOption::Any,
            DefaultsOption::All,
            c"Temporal.Instant.prototype.toLocaleString".p(),
        )
    }

    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
    pub unsafe fn add(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
        assign_return_on_exception!(
            other_duration.p(),
            to_temporal_duration(isolate, temporal_duration_like, JS_TEMPORAL_INSTANT_ADD_METHOD_NAME.p().cast())
        );
        rt::object!(ResultInstant, mut added = (*Ptr::to(&mut rt::scoped(handle.wrapped_rust()).0).arrow_mut()).add((*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref()));
        construct_rust_wrapping_type_result(isolate, added.p())
    }
}

pub static JS_TEMPORAL_INSTANT_ADD_METHOD_NAME: rt::Const<[i8; 32]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.add"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
    pub unsafe fn subtract(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        temporal_duration_like: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<Self> {
        let mut other_duration = <DirectHandle<JSTemporalDuration>>::new();
        assign_return_on_exception!(
            other_duration.p(),
            to_temporal_duration(isolate, temporal_duration_like, JS_TEMPORAL_INSTANT_SUBTRACT_METHOD_NAME.p().cast())
        );
        rt::object!(ResultInstant, mut subtracted = Ptr::to(&mut rt::scoped(handle.wrapped_rust()).0).arrow_mut().subtract((*Ptr::to(&mut rt::scoped(other_duration.wrapped_rust()).0)).deref()));
        construct_rust_wrapping_type_result(isolate, subtracted.p())
    }
}

pub static JS_TEMPORAL_INSTANT_SUBTRACT_METHOD_NAME: rt::Const<[i8; 37]> =
    rt::Const::new(rt::chars(b"Temporal.Duration.prototype.subtract"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
    pub unsafe fn until(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_instant(
            isolate,
            rt::MemberFn::new(
                Instant::until_plain
                    as unsafe fn(*mut ResultDuration, *const Instant, *const Instant, DifferenceSettings),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_INSTANT_UNTIL_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_INSTANT_UNTIL_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.until"));

impl JSTemporalInstant {
    /// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
    pub unsafe fn since(
        isolate: Ptr<Isolate>,
        handle: DirectHandle<Self>,
        other: DirectHandle<Object, Handle<Object>>,
        options: DirectHandle<Object, Handle<Object>>,
    ) -> MaybeDirectHandle<JSTemporalDuration> {
        generic_difference_temporal_js_temporal_instant(
            isolate,
            rt::MemberFn::new(
                Instant::since_plain
                    as unsafe fn(*mut ResultDuration, *const Instant, *const Instant, DifferenceSettings),
            ),
            UnitGroup::Time,
            Unit::new(Unit::NANOSECOND),
            handle,
            other,
            options,
            JS_TEMPORAL_INSTANT_SINCE_METHOD_NAME.p().cast(),
        )
    }
}

pub static JS_TEMPORAL_INSTANT_SINCE_METHOD_NAME: rt::Const<[i8; 33]> =
    rt::Const::new(rt::chars(b"Temporal.Instant.prototype.since"));

/// https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
pub unsafe fn js_temporal_now_time_zone_id(isolate: Ptr<Isolate>) -> MaybeDirectHandle<String> {
    // 1. Return SystemTimeZoneIdentifier().

    rt::object!(string, tz_str = Intl::default_time_zone());
    rt::local!(builder = IncrementalStringBuilder::construct(isolate));
    builder.append_string(tz_str.to_basic_string_view());
    MaybeDirectHandle::from_direct_handle(builder.finish(ShouldThrow::ThrowOnError).to_handle_checked())
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/js_temporal_objects.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
