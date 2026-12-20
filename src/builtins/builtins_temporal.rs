// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-temporal.cc

use std::ptr;
use crate::lib::string::string;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Calendar::Calendar;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::Duration::Duration;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDate::PlainDate;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainDateTime::PlainDateTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainMonthDay::PlainMonthDay;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainTime::PlainTime;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::PlainYearMonth::PlainYearMonth;
use crate::lib::third_party::rust::chromium_crates_io::vendor::temporal_capi_v0_2::bindings::cpp::temporal_rs::ZonedDateTime::ZonedDateTime;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{
    is_js_temporal_duration, is_js_temporal_instant, is_js_temporal_plain_date, is_js_temporal_plain_date_time,
    is_js_temporal_plain_month_day, is_js_temporal_plain_time, is_js_temporal_plain_year_month,
    is_js_temporal_zoned_date_time,
};
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalPlainDate, JSTemporalPlainDateTime, JSTemporalPlainMonthDay,
    JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime, js_temporal_now_time_zone_id,
};
use crate::src::objects::managed::CppGCManagedPtr;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::{Null, Oddball};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::{JSAny, Number, Union};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// Converts empty to undefined (temporal_capi returns empty era codes when
// undefined)
macro_rules! convert_nullable_ascii_string {
    ($value:expr, $isolate:expr) => {
        if !crate::lib::string::string::empty(&raw const $value) {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory_base::FactoryBase::new_string_from_ascii_checked_string_view(
                    crate::src::execution::isolate::Isolate::factory($isolate)
                        as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>,
                    crate::lib::string::string::to_basic_string_view(&raw const $value),
                    crate::src::common::globals::AllocationType::Young,
                )
                .deref()
                .base
                .base,
            );
        } else {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(
                crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::undefined_value(
                    crate::src::execution::isolate::Isolate::factory($isolate)
                        as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>,
                )
                .deref()
                .base
                .base,
            );
        }
    };
}
pub(crate) use convert_nullable_ascii_string;

// converts nullopt to undefined
macro_rules! convert_nullable_integer {
    ($value:expr, $isolate:expr) => {
        if $value.base.base.base.base.base.has_value() {
            return crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::new_number_young(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>, *crate::lib::optional::optional::value_mut(&raw mut $value) as f64).deref_2().base;
        } else {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::undefined_value(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>).deref().base.base);
        }
    };
}
pub(crate) use convert_nullable_integer;

macro_rules! convert_nullable_integer_2 {
    ($value:expr, $isolate:expr) => {
        if $value.base.base.base.base.base.has_value() {
            return crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::new_number_young(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>, *crate::lib::optional::optional::<u8>::value_mut_u8(&raw mut $value) as f64).deref_2().base;
        } else {
            return crate::src::objects::tagged::TaggedObject::from_tagged_impl(crate::src::heap::factory_base::FactoryBase::<crate::src::heap::factory::Factory>::undefined_value(crate::src::execution::isolate::Isolate::factory($isolate) as *mut crate::src::heap::factory_base::FactoryBase<crate::src::heap::factory::Factory>).deref().base.base);
        }
    };
}
pub(crate) use convert_nullable_integer_2;

//
// Now

//
// Now

/// https://tc39.es/proposal-temporal/#sec-temporal.now.instant
pub unsafe fn builtin_impl_temporal_now_instant(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    //
    // Now
    //

    // https://tc39.es/proposal-temporal/#sec-temporal.now.instant
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::now(isolate).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowInstant(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Now
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.now.instant
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_now_instant(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
pub unsafe fn builtin_impl_temporal_now_time_zone_id(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<String>::new();
    if !js_temporal_now_time_zone_id(isolate).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowTimeZoneId(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_now_time_zone_id(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
pub unsafe fn builtin_impl_temporal_now_plain_date_time_iso(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::now_iso(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowPlainDateTimeISO(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_now_plain_date_time_iso(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
pub unsafe fn builtin_impl_temporal_now_plain_date_iso(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDate::now_iso(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowPlainDateISO(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_now_plain_date_iso(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
pub unsafe fn builtin_impl_temporal_now_plain_time_iso(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainTime::now_iso(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowPlainTimeISO(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_now_plain_time_iso(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
pub unsafe fn builtin_impl_temporal_now_zoned_date_time_iso(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::now_iso(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowZonedDateTimeISO(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_now_zoned_date_time_iso(args, isolate).base.ptr()
    }
}

//
// PlainDate

//
// PlainDate

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate
pub unsafe fn builtin_impl_temporal_plain_date_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // calendar_like
    // iso_year
    // iso_month
    // iso_day
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDate::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 4)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        //
        // PlainDate
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
pub unsafe fn builtin_impl_temporal_plain_date_from(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDate::from(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
pub unsafe fn builtin_impl_temporal_plain_date_compare(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalPlainDate::compare(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_compare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.calendarid
pub unsafe fn builtin_impl_temporal_plain_date_prototype_calendar_id(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.calendarId".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = Calendar::identifier(PlainDate::calendar(CppGCManagedPtr::arrow_mut(&raw mut rust)));
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeCalendarId(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.calendarid
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_calendar_id(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.era
pub unsafe fn builtin_impl_temporal_plain_date_prototype_era(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.era
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.era".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    PlainDate::era(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    convert_nullable_ascii_string!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.era
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_era(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.erayear
pub unsafe fn builtin_impl_temporal_plain_date_prototype_era_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.eraYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let mut value = PlainDate::era_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.erayear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_era_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.year
pub unsafe fn builtin_impl_temporal_plain_date_prototype_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.year
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.year".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value as isize,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.year
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.month
pub unsafe fn builtin_impl_temporal_plain_date_prototype_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.month
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.month".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.month
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthcode
pub unsafe fn builtin_impl_temporal_plain_date_prototype_month_code(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.monthCode".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    PlainDate::month_code(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_basic_string_view(&raw const value),
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeMonthCode(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthcode
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_month_code(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.day
pub unsafe fn builtin_impl_temporal_plain_date_prototype_day(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.day".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::day(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.day
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_day(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofweek
pub unsafe fn builtin_impl_temporal_plain_date_prototype_day_of_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.dayOfWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::day_of_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_day_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofyear
pub unsafe fn builtin_impl_temporal_plain_date_prototype_day_of_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.dayOfYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::day_of_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDayOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_day_of_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.weekofyear
pub unsafe fn builtin_impl_temporal_plain_date_prototype_week_of_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.weekofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.weekOfYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let mut value = PlainDate::week_of_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer_2!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeWeekOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.weekofyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_week_of_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.yearofweek
pub unsafe fn builtin_impl_temporal_plain_date_prototype_year_of_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.yearofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.YearOfWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let mut value = PlainDate::year_of_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeYearOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.yearofweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_year_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinweek
pub unsafe fn builtin_impl_temporal_plain_date_prototype_days_in_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.daysInWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::days_in_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDaysInWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_days_in_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinmonth
pub unsafe fn builtin_impl_temporal_plain_date_prototype_days_in_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.daysInMonth".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::days_in_month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinmonth
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_days_in_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinyear
pub unsafe fn builtin_impl_temporal_plain_date_prototype_days_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.daysInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::days_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_days_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthsinyear
pub unsafe fn builtin_impl_temporal_plain_date_prototype_months_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.monthsInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::months_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthsinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_months_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.inleapyear
pub unsafe fn builtin_impl_temporal_plain_date_prototype_in_leap_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.inLeapYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDate>, rust = JSTemporalPlainDate::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDate::in_leap_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.inleapyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_in_leap_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
pub unsafe fn builtin_impl_temporal_plain_date_prototype_to_plain_year_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toPlainYearMonth".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    if !JSTemporalPlainDate::to_plain_year_month(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToPlainYearMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_to_plain_year_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
pub unsafe fn builtin_impl_temporal_plain_date_prototype_to_plain_month_day(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toPlainMonthDay".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    if !JSTemporalPlainDate::to_plain_month_day(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToPlainMonthDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_to_plain_month_day(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
pub unsafe fn builtin_impl_temporal_plain_date_prototype_add(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.add".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDate::add(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_add(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.substract
pub unsafe fn builtin_impl_temporal_plain_date_prototype_subtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.substract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.subtract".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDate::subtract(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.substract
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_subtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
pub unsafe fn builtin_impl_temporal_plain_date_prototype_with(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.with".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDate::with(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_with(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
pub unsafe fn builtin_impl_temporal_plain_date_prototype_with_calendar(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.withCalendar".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDate::with_calendar(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeWithCalendar(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_with_calendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
pub unsafe fn builtin_impl_temporal_plain_date_prototype_until(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.until".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainDate::until(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_until(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
pub unsafe fn builtin_impl_temporal_plain_date_prototype_since(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.since".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainDate::since(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_since(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
pub unsafe fn builtin_impl_temporal_plain_date_prototype_equals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.equals".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalPlainDate::equals(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_equals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
pub unsafe fn builtin_impl_temporal_plain_date_prototype_to_plain_date_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toPlainDateTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDate::to_plain_date_time(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToPlainDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_to_plain_date_time(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
pub unsafe fn builtin_impl_temporal_plain_date_prototype_to_zoned_date_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toZonedDateTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalPlainDate::to_zoned_date_time(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToZonedDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_to_zoned_date_time(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
pub unsafe fn builtin_impl_temporal_plain_date_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainDate::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_plain_date_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainDate::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
pub unsafe fn builtin_impl_temporal_plain_date_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDate, JSAny, _, Handle<JSTemporalPlainDate>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainDate::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.valueof
pub unsafe fn builtin_impl_temporal_plain_date_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainDate.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainDate.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_prototype_value_of(args, isolate).base.ptr()
    }
}

//
// PlainTime

//
// PlainTime

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime
pub unsafe fn builtin_impl_temporal_plain_time_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // nanosecond
    // hour
    // minute
    // second
    // millisecond
    // microsecond
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainTime::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 4)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 5)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 6)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimeConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        //
        // PlainTime
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
pub unsafe fn builtin_impl_temporal_plain_time_from(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainTime::from(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimeFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
pub unsafe fn builtin_impl_temporal_plain_time_compare(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalPlainTime::compare(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimeCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_compare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.hour
pub unsafe fn builtin_impl_temporal_plain_time_prototype_hour(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.hour
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.hour".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust = JSTemporalPlainTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainTime::hour(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeHour(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.hour
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_hour(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.minute
pub unsafe fn builtin_impl_temporal_plain_time_prototype_minute(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.minute
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.minute".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust = JSTemporalPlainTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainTime::minute(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeMinute(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.minute
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_minute(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.second
pub unsafe fn builtin_impl_temporal_plain_time_prototype_second(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.second
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.second".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust = JSTemporalPlainTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainTime::second(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeSecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.second
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_second(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.millisecond
pub unsafe fn builtin_impl_temporal_plain_time_prototype_millisecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.millisecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.millisecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust = JSTemporalPlainTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainTime::millisecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeMillisecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.millisecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_millisecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.microsecond
pub unsafe fn builtin_impl_temporal_plain_time_prototype_microsecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.microsecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.microsecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust = JSTemporalPlainTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainTime::microsecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeMicrosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.microsecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_microsecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.nanosecond
pub unsafe fn builtin_impl_temporal_plain_time_prototype_nanosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.nanosecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.nanosecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainTime>, rust = JSTemporalPlainTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainTime::nanosecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeNanosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.nanosecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_nanosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
pub unsafe fn builtin_impl_temporal_plain_time_prototype_add(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.add".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainTime::add(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_add(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
pub unsafe fn builtin_impl_temporal_plain_time_prototype_subtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.subtract".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainTime::subtract(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_subtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
pub unsafe fn builtin_impl_temporal_plain_time_prototype_with(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.with".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainTime::with(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_with(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
pub unsafe fn builtin_impl_temporal_plain_time_prototype_until(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.until".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainTime::until(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_until(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
pub unsafe fn builtin_impl_temporal_plain_time_prototype_since(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.since".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainTime::since(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_since(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
pub unsafe fn builtin_impl_temporal_plain_time_prototype_round(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.round".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainTime::round(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_round(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
pub unsafe fn builtin_impl_temporal_plain_time_prototype_equals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.equals".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalPlainTime::equals(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_equals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
pub unsafe fn builtin_impl_temporal_plain_time_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainTime::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_plain_time_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainTime::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindtimeprototype.tojson
pub unsafe fn builtin_impl_temporal_plain_time_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindtimeprototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainTime, JSAny, _, Handle<JSTemporalPlainTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainTime::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindtimeprototype.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.valueof
pub unsafe fn builtin_impl_temporal_plain_time_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainTime.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainTime.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_time_prototype_value_of(args, isolate).base.ptr()
    }
}

//
// PlainDateTime

//
// PlainDateTime

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime
pub unsafe fn builtin_impl_temporal_plain_date_time_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // calendar_like
    // iso_year
    // iso_month
    // iso_day
    // hour
    // minute
    // second
    // millisecond
    // microsecond
    // nanosecond
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 4)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 5)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 6)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 7)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 8)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 9)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 10)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimeConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        //
        // PlainDateTime
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
pub unsafe fn builtin_impl_temporal_plain_date_time_from(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::from(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimeFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
pub unsafe fn builtin_impl_temporal_plain_date_time_compare(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalPlainDateTime::compare(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimeCompare(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_compare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.calendarid
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_calendar_id(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.calendarId".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = Calendar::identifier(PlainDateTime::calendar(CppGCManagedPtr::arrow_mut(&raw mut rust)));
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeCalendarId(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.calendarid
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_calendar_id(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.year".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value as isize,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_year(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_era(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.era".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    PlainDateTime::era(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    convert_nullable_ascii_string!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_era(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.erayear
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_era_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.eraYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = PlainDateTime::era_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.erayear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_era_year(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.month".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthcode
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_month_code(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.monthCode".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    PlainDateTime::month_code(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_basic_string_view(&raw const value),
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMonthCode(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthcode
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_month_code(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.day
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_day(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.day".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::day(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.day
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_day(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.hour
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_hour(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.hour
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.hour".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::hour(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeHour(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.hour
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_hour(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.minute
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_minute(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.minute
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.minute".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::minute(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMinute(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.minute
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_minute(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.second
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_second(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.second
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.second".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::second(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeSecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.second
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_second(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.millisecond
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_millisecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.millisecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.millisecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::millisecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMillisecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.millisecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_millisecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.microsecond
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_microsecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.microsecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.microsecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::microsecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMicrosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.microsecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_microsecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.nanosecond
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_nanosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.nanosecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.nanosecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::nanosecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeNanosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.nanosecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_nanosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofweek
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_day_of_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.dayOfWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::day_of_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_day_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofyear
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_day_of_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.dayOfYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::day_of_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDayOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_day_of_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.weekofyear
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_week_of_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.weekofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.weekOfYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = PlainDateTime::week_of_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer_2!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeWeekOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.weekofyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_week_of_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.yearofweek
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_year_of_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.yearofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.YearOfWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = PlainDateTime::year_of_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeYearOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.yearofweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_year_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinweek
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_days_in_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.daysInWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::days_in_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDaysInWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_days_in_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinmonth
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_days_in_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.daysInMonth".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::days_in_month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinmonth
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_days_in_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinyear
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_days_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.daysInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::days_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_days_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthsinyear
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_months_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.monthsInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::months_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthsinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_months_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.inleapyear
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_in_leap_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.inLeapYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainDateTime>, rust = JSTemporalPlainDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = PlainDateTime::in_leap_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.inleapyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_in_leap_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_with(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.with".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::with(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_with(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplainTime
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_with_plain_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplainTime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.withPlainTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::with_plain_time(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeWithPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplainTime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_with_plain_time(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_with_calendar(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.withCalendar".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::with_calendar(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeWithCalendar(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_with_calendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_add(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.add".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::add(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_add(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_subtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.subtract".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::subtract(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_subtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_until(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.until".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainDateTime::until(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_until(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_since(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.since".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainDateTime::since(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_since(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_round(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.round".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalPlainDateTime::round(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_round(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_equals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.equals".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalPlainDateTime::equals(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_equals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainDateTime::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainDateTime::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainddatetimeprototype.tojson
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainddatetimeprototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainDateTime::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainddatetimeprototype.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.valueof
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainDateTime.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainDateTime.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_value_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_to_zoned_date_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toZonedDateTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalPlainDateTime::to_zoned_date_time(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeToZonedDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_to_zoned_date_time(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_to_plain_date(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toPlainDate".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainDateTime::to_plain_date(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_to_plain_date(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
pub unsafe fn builtin_impl_temporal_plain_date_time_prototype_to_plain_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toPlainTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainDateTime, JSAny, _, Handle<JSTemporalPlainDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalPlainDateTime::to_plain_time(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeToPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_date_time_prototype_to_plain_time(args, isolate).base.ptr()
    }
}

//
// PlainYearMonth

//
// PlainYearMonth

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth
pub unsafe fn builtin_impl_temporal_plain_year_month_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // reference_iso_day
    // iso_year
    // iso_month
    // calendar_like
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    if !JSTemporalPlainYearMonth::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 4)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        //
        // PlainYearMonth
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
pub unsafe fn builtin_impl_temporal_plain_year_month_from(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    if !JSTemporalPlainYearMonth::from(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthFrom(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
pub unsafe fn builtin_impl_temporal_plain_year_month_compare(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalPlainYearMonth::compare(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthCompare(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_compare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.calendarid
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_calendar_id(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.calendarId".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let value = Calendar::identifier(PlainYearMonth::calendar(CppGCManagedPtr::arrow_mut(&raw mut rust)));
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeCalendarId(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.calendarid
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_calendar_id(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.year
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.year
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.year".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let value = PlainYearMonth::year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value as isize,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.year
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.era
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_era(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.era
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.era".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    PlainYearMonth::era(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    convert_nullable_ascii_string!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.era
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_era(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.erayear
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_era_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.eraYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let mut value = PlainYearMonth::era_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.erayear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_era_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.month
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.month
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.month".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let value = PlainYearMonth::month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.month
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthcode
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_month_code(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.monthCode".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    PlainYearMonth::month_code(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_basic_string_view(&raw const value),
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeMonthCode(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthcode
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_month_code(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinmonth
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_days_in_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.daysInMonth".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let value = PlainYearMonth::days_in_month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinmonth
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_days_in_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinyear
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_days_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.daysInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let value = PlainYearMonth::days_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_days_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthsinyear
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_months_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.monthsInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let value = PlainYearMonth::months_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthsinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_months_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.inleapyear
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_in_leap_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.inLeapYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainYearMonth>, rust = JSTemporalPlainYearMonth::wrapped_rust(obj.arrow().arrow()));
    let value = PlainYearMonth::in_leap_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.inleapyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_in_leap_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_with(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.with".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    if !JSTemporalPlainYearMonth::with(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_with(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_add(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.add".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    if !JSTemporalPlainYearMonth::add(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_add(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_subtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.subtract".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    if !JSTemporalPlainYearMonth::subtract(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_subtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_until(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.until".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainYearMonth::until(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_until(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_since(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.since".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalPlainYearMonth::since(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_since(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_equals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.equals".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalPlainYearMonth::equals(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_equals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tostring
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainYearMonth::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainYearMonth::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tojson
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainYearMonth::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.valueof
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainYearMonth.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainYearMonth.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_value_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
pub unsafe fn builtin_impl_temporal_plain_year_month_prototype_to_plain_date(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_year_month(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toPlainDate".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainYearMonth, JSAny, _, Handle<JSTemporalPlainYearMonth>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainYearMonth::to_plain_date(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_year_month_prototype_to_plain_date(args, isolate).base.ptr()
    }
}

//
// PlainMonthDay

//
// PlainMonthDay

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday
pub unsafe fn builtin_impl_temporal_plain_month_day_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // reference_iso_year
    // iso_month
    // iso_day
    // calendar_like
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    if !JSTemporalPlainMonthDay::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 4)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        //
        // PlainMonthDay
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
pub unsafe fn builtin_impl_temporal_plain_month_day_from(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    if !JSTemporalPlainMonthDay::from(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.calendarid
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_calendar_id(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.calendarId".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainMonthDay>, rust = JSTemporalPlainMonthDay::wrapped_rust(obj.arrow().arrow()));
    let value = Calendar::identifier(PlainMonthDay::calendar(CppGCManagedPtr::arrow_mut(&raw mut rust)));
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeCalendarId(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.calendarid
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_calendar_id(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.day
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_day(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.day".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainMonthDay>, rust = JSTemporalPlainMonthDay::wrapped_rust(obj.arrow().arrow()));
    let value = PlainMonthDay::day(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.day
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_day(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.monthcode
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_month_code(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.monthCode".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<PlainMonthDay>, rust = JSTemporalPlainMonthDay::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    PlainMonthDay::month_code(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_basic_string_view(&raw const value),
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeMonthCode(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.monthcode
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_month_code(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_with(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.with".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    if !JSTemporalPlainMonthDay::with(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_with(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_equals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.equals".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalPlainMonthDay::equals(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_equals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainMonthDay::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.tojson
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainMonthDay::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalPlainMonthDay::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.valueof
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainMonthDay.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainMonthDay.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_value_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
pub unsafe fn builtin_impl_temporal_plain_month_day_prototype_to_plain_date(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_plain_month_day(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toPlainDate".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalPlainMonthDay, JSAny, _, Handle<JSTemporalPlainMonthDay>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalPlainMonthDay::to_plain_date(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_plain_month_day_prototype_to_plain_date(args, isolate).base.ptr()
    }
}

//
// ZonedDateTime

//
// ZonedDateTime

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime
pub unsafe fn builtin_impl_temporal_zoned_date_time_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // calendar_like
    // epoch_nanoseconds
    // time_zone_like
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimeConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        //
        // ZonedDateTime
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
pub unsafe fn builtin_impl_temporal_zoned_date_time_from(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::from(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimeFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
pub unsafe fn builtin_impl_temporal_zoned_date_time_compare(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalZonedDateTime::compare(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimeCompare(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_compare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.calendarid
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_calendar_id(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.calendarId".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = Calendar::identifier(ZonedDateTime::calendar(CppGCManagedPtr::arrow_mut(&raw mut rust)));
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeCalendarId(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.calendarid
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_calendar_id(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_time_zone_id(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.time_zone".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalZonedDateTime::time_zone_id(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeTimeZoneId(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_time_zone_id(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.year".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value as isize,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.era
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_era(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.era
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.era".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    ZonedDateTime::era(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    convert_nullable_ascii_string!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.era
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_era(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.erayear
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_era_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.eraYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = ZonedDateTime::era_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.erayear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_era_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.month
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.month
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.month".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.month
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthcode
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_month_code(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.monthCode".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = rt::room!(string);
    ZonedDateTime::month_code(&raw mut value, CppGCManagedPtr::arrow_mut(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    TaggedObject::from_tagged_impl(
        FactoryBase::new_string_from_ascii_checked_string_view(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_basic_string_view(&raw const value),
            AllocationType::Young,
        )
        .deref()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMonthCode(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthcode
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_month_code(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.day
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_day(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.day".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::day(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.day
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_day(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hour
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_hour(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hour
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.hour".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::hour(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeHour(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hour
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_hour(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.minute
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_minute(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.minute
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.minute".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::minute(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMinute(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.minute
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_minute(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.second
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_second(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.second
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.second".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::second(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeSecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.second
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_second(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.millisecond
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_millisecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.millisecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.millisecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::millisecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMillisecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.millisecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_millisecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.microsecond
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_microsecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.microsecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.microsecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::microsecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMicrosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.microsecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_microsecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.nanosecond
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_nanosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.nanosecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.nanosecond".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::nanosecond(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeNanosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.nanosecond
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_nanosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochmilliseconds
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_epoch_milliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochmilliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.epochMilliseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::epoch_milliseconds(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value as f64)
        .deref_2()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEpochMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochmilliseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_epoch_milliseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_epoch_nanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.nanoseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<BigInt>::new();
    if !JSTemporalZonedDateTime::epoch_nanoseconds(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEpochNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_epoch_nanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofweek
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_day_of_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.dayOfWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::day_of_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_day_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofyear
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_day_of_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.dayOfYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::day_of_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDayOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_day_of_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.weekofyear
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_week_of_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.weekofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.weekOfYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = ZonedDateTime::week_of_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer_2!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeWeekOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.weekofyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_week_of_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.yearofweek
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_year_of_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.yearofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.YearOfWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let mut value = ZonedDateTime::year_of_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    convert_nullable_integer!(value, isolate);
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeYearOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.yearofweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_year_of_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_hours_in_day(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.hoursInDay".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<Number>::new();
    if !JSTemporalZonedDateTime::hours_in_day(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    result.deref_2().base
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeHoursInDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_hours_in_day(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinweek
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_days_in_week(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.daysInWeek".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::days_in_week(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDaysInWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinweek
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_days_in_week(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinmonth
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_days_in_month(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.daysInMonth".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::days_in_month(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinmonth
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_days_in_month(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinyear
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_days_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.daysInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::days_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_days_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthsinyear
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_months_in_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.monthsInYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::months_in_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(Smi::from_int(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthsinyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_months_in_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.inleapyear
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_in_leap_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.inLeapYear".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<ZonedDateTime>, rust = JSTemporalZonedDateTime::wrapped_rust(obj.arrow().arrow()));
    let value = ZonedDateTime::in_leap_year(CppGCManagedPtr::arrow_mut(&raw mut rust));
    TaggedObject::from_tagged_impl(
        FactoryBase::to_boolean(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value).deref().base.base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.inleapyear
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_in_leap_year(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_offset_nanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.offsetNanoseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<Object>::new();
    if !JSTemporalZonedDateTime::offset_nanoseconds(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    result.deref_object()
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeOffsetNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_offset_nanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_offset(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.offset".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalZonedDateTime::offset(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeOffset(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_offset(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_with(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.with".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::with(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_with(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_with_plain_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.withPlainTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::with_plain_time(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeWithPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_with_plain_time(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_with_time_zone(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.withTimeZone".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::with_time_zone(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeWithTimeZone(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_with_time_zone(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_with_calendar(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.withCalendar".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::with_calendar(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeWithCalendar(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_with_calendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_add(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.add".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::add(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_add(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_subtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.subtract".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::subtract(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_subtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_since(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.since".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalZonedDateTime::since(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_since(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_until(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.until".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalZonedDateTime::until(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_until(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_round(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.round".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::round(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_round(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_equals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.equals".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalZonedDateTime::equals(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_equals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalZonedDateTime::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalZonedDateTime::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zonedddatetimeprototype.tojson
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zonedddatetimeprototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalZonedDateTime::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zonedddatetimeprototype.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.valueof
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.ZonedDateTime.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.ZonedDateTime.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_value_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_start_of_day(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.startOfDay".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalZonedDateTime::start_of_day(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeStartOfDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_start_of_day(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_get_time_zone_transition(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.getTimeZoneTransition".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<Union<JSTemporalZonedDateTime, Null>>::new();
    if !JSTemporalZonedDateTime::get_time_zone_transition(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_3().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeGetTimeZoneTransition(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_get_time_zone_transition(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_to_instant(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toInstant".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalZonedDateTime::to_instant(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToInstant(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_to_instant(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_to_plain_date(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toPlainDate".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    if !JSTemporalZonedDateTime::to_plain_date(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_to_plain_date(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_to_plain_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toPlainTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    if !JSTemporalZonedDateTime::to_plain_time(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_to_plain_time(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
pub unsafe fn builtin_impl_temporal_zoned_date_time_prototype_to_plain_date_time(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_zoned_date_time(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toPlainDateTime".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalZonedDateTime, JSAny, _, Handle<JSTemporalZonedDateTime>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    if !JSTemporalZonedDateTime::to_plain_date_time(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToPlainDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_zoned_date_time_prototype_to_plain_date_time(args, isolate).base.ptr()
    }
}

//
// Duration

//
// Duration

/// https://tc39.es/proposal-temporal/#sec-temporal.duration
pub unsafe fn builtin_impl_temporal_duration_constructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // nanoseconds
    // years
    // months
    // weeks
    // days
    // hours
    // minutes
    // seconds
    // milliseconds
    // microseconds
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 4)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 5)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 6)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 7)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 8)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 9)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 10)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        //
        // Duration
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.duration
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.from
pub unsafe fn builtin_impl_temporal_duration_from(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::from(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
pub unsafe fn builtin_impl_temporal_duration_compare(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalDuration::compare(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 3)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_compare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.years
pub unsafe fn builtin_impl_temporal_duration_prototype_years(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.years
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.years".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::years(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeYears(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.years
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_years(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.months
pub unsafe fn builtin_impl_temporal_duration_prototype_months(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.months
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.months".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::months(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeMonths(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.months
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_months(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.weeks
pub unsafe fn builtin_impl_temporal_duration_prototype_weeks(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.weeks
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.weeks".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::weeks(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeWeeks(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.weeks
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_weeks(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.days
pub unsafe fn builtin_impl_temporal_duration_prototype_days(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.days
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.days".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::days(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeDays(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.days
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_days(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.hours
pub unsafe fn builtin_impl_temporal_duration_prototype_hours(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.hours
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.hours".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::hours(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeHours(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.hours
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_hours(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.minutes
pub unsafe fn builtin_impl_temporal_duration_prototype_minutes(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.minutes
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.minutes".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::minutes(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeMinutes(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.minutes
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_minutes(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.seconds
pub unsafe fn builtin_impl_temporal_duration_prototype_seconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.seconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.seconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::seconds(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeSeconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.seconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_seconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.milliseconds
pub unsafe fn builtin_impl_temporal_duration_prototype_milliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.milliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.milliseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::milliseconds(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        value,
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.milliseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_milliseconds(args, isolate).base.ptr()
    }
}

/// In theory the Duration may have millisecond values that are out of range for
/// a float (but in range for a BigInt). Spec asks these functions to be
/// converted to a Number so we can just produce Infinity when we are out of
/// range.
/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.microseconds
pub unsafe fn builtin_impl_temporal_duration_prototype_microseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // In theory the Duration may have millisecond values that are out of range for
    // a float (but in range for a BigInt). Spec asks these functions to be
    // converted to a Number so we can just produce Infinity when we are out of
    // range.
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.microseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.microseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::microseconds(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .deref_2()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeMicroseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // In theory the Duration may have millisecond values that are out of range for
        // a float (but in range for a BigInt). Spec asks these functions to be
        // converted to a Number so we can just produce Infinity when we are out of
        // range.
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.microseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_microseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.nanoseconds
pub unsafe fn builtin_impl_temporal_duration_prototype_nanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.nanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.nanoseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    rt::scoped!(CppGCManagedPtr<Duration>, rust = JSTemporalDuration::wrapped_rust(obj.arrow().arrow()));
    let value = Duration::nanoseconds(CppGCManagedPtr::arrow_mut(&raw mut rust));
    FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .deref_2()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.nanoseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_nanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
pub unsafe fn builtin_impl_temporal_duration_prototype_sign(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.sign".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalDuration::sign(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeSign(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_sign(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
pub unsafe fn builtin_impl_temporal_duration_prototype_blank(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.blank".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalDuration::blank(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeBlank(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_blank(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
pub unsafe fn builtin_impl_temporal_duration_prototype_with(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.with".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::with(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_with(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
pub unsafe fn builtin_impl_temporal_duration_prototype_negated(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.negated".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::negated(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeNegated(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_negated(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
pub unsafe fn builtin_impl_temporal_duration_prototype_abs(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.abs".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::abs(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeAbs(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_abs(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
pub unsafe fn builtin_impl_temporal_duration_prototype_add(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.add".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::add(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_add(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
pub unsafe fn builtin_impl_temporal_duration_prototype_subtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.subtract".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::subtract(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_subtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
pub unsafe fn builtin_impl_temporal_duration_prototype_round(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.round".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalDuration::round(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_round(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
pub unsafe fn builtin_impl_temporal_duration_prototype_total(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.total".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<Number>::new();
    if !JSTemporalDuration::total(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    result.deref_2().base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeTotal(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_total(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
pub unsafe fn builtin_impl_temporal_duration_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalDuration::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.tojson
pub unsafe fn builtin_impl_temporal_duration_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalDuration::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_duration_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_duration(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalDuration, JSAny, _, Handle<JSTemporalDuration>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalDuration::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.valueof
pub unsafe fn builtin_impl_temporal_duration_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.Duration.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.Duration.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_duration_prototype_value_of(args, isolate).base.ptr()
    }
}

/// Instant
/// https://tc39.es/proposal-temporal/#sec-temporal.instant
pub unsafe fn builtin_impl_temporal_instant_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // Instant
    // https://tc39.es/proposal-temporal/#sec-temporal.instant
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::constructor(
        isolate,
        DirectHandle::from_handle(args.target()),
        DirectHandle::from_handle(args.new_target()),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // Instant
        // https://tc39.es/proposal-temporal/#sec-temporal.instant
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_constructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.from
pub unsafe fn builtin_impl_temporal_instant_from(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::from(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.from
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_from(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
pub unsafe fn builtin_impl_temporal_instant_from_epoch_milliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::from_epoch_milliseconds(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantFromEpochMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_from_epoch_milliseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
pub unsafe fn builtin_impl_temporal_instant_from_epoch_nanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::from_epoch_nanoseconds(isolate, DirectHandle::from_handle(args.at_or_undefined(isolate, 1)))
        .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantFromEpochNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_from_epoch_nanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
pub unsafe fn builtin_impl_temporal_instant_compare(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    if !JSTemporalInstant::compare(
        isolate,
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref_smi().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_compare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochnanoseconds
pub unsafe fn builtin_impl_temporal_instant_prototype_epoch_nanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.epochNanoseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<BigInt>::new();
    if !JSTemporalInstant::epoch_nanoseconds(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeEpochNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochnanoseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_epoch_nanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochmilliseconds
pub unsafe fn builtin_impl_temporal_instant_prototype_epoch_milliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochmilliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.epochMilliseconds".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<Number>::new();
    if !JSTemporalInstant::epoch_milliseconds(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    result.deref_2().base
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeEpochMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochmilliseconds
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_epoch_milliseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
pub unsafe fn builtin_impl_temporal_instant_prototype_add(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.add".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::add(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_add(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
pub unsafe fn builtin_impl_temporal_instant_prototype_subtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.subtract".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::subtract(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_subtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
pub unsafe fn builtin_impl_temporal_instant_prototype_until(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.until".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalInstant::until(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_until(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
pub unsafe fn builtin_impl_temporal_instant_prototype_since(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.since".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    if !JSTemporalInstant::since(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_since(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
pub unsafe fn builtin_impl_temporal_instant_prototype_round(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.round".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    if !JSTemporalInstant::round(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_round(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
pub unsafe fn builtin_impl_temporal_instant_prototype_equals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.equals".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<Oddball>::new();
    if !JSTemporalInstant::equals(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_equals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
pub unsafe fn builtin_impl_temporal_instant_prototype_to_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalInstant::to_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_to_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
pub unsafe fn builtin_impl_temporal_instant_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toLocaleString".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalInstant::to_locale_string(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
pub unsafe fn builtin_impl_temporal_instant_prototype_to_json(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toJSON".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<String>::new();
    if !JSTemporalInstant::to_json(isolate, DirectHandle::from_handle(obj)).to(&raw mut result) {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_to_json(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.valueof
pub unsafe fn builtin_impl_temporal_instant_prototype_value_of(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::throw(
        isolate,
        TaggedObject::from_tagged_impl(
            Factory::new_type_error_with_2_args_string_handle_handle(
                Isolate::factory(isolate),
                MessageTemplate::DoNotUse,
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.Instant.prototype.valueOf".as_ptr(),
                    AllocationType::Young,
                ),
                FactoryBase::new_string_from_ascii_checked(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.Instant.prototype.compare for comparison.".as_ptr(),
                    AllocationType::Young,
                ),
            )
            .deref()
            .base
            .base,
        ),
        ptr::null_mut(),
        false,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeValueOf(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.valueof
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_value_of(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
pub unsafe fn builtin_impl_temporal_instant_prototype_to_zoned_date_time_iso(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_temporal_instant(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toZonedDateTimeISO".as_ptr(),
                        AllocationType::Young,
                    ),
                    args.receiver(),
                )
                .deref()
                .base
                .base,
            ),
            ptr::null_mut(),
            false,
        );
    }
    let obj = cast::<JSTemporalInstant, JSAny, _, Handle<JSTemporalInstant>>(args.receiver());
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    if !JSTemporalInstant::to_zoned_date_time_iso(
        isolate,
        DirectHandle::from_handle(obj),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
    )
    .to(&raw mut result)
    {
        rt::dcheck!(Isolate::has_exception(isolate));
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    rt::dcheck!(!Isolate::has_exception(isolate));
    TaggedObject::from_tagged_impl(result.deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeToZonedDateTimeISO(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_temporal_instant_prototype_to_zoned_date_time_iso(args, isolate).base.ptr()
    }
}
