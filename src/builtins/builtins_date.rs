// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-date.cc

use std::ptr;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::math::{isfinite_f64, isnan_f64};
use crate::lib::optional::optional;
use crate::lib::string_view::string_view;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{AllocationType, ToPrimitiveHint};
use crate::src::common::message_template::MessageTemplate;
use crate::src::date::date::{
    DateCache, ToDateStringMode, make_date, make_day, make_time, parse_date_time_string, to_date_string,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_2,
    assign_return_failure_on_exception_3, return_result_or_failure, return_result_or_failure_2,
    throw_new_error_return_failure,
};
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::double_to_integer;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::{HeapObject, is_js_date, is_string};
use crate::src::objects::js_date_time_format::{DefaultsOption, JSDateTimeFormat, RequiredOption};
use crate::src::objects::js_objects::{JSDate, JSReceiver};
use crate::src::objects::js_temporal_objects::create_temporal_instant_with_validity_check;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, is_callable};
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedObject;
use crate::src::objects::union::{JSAny, Number};
use crate::src::roots::roots::ReadOnlyRoots;
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_context_heap_object};

// -----------------------------------------------------------------------------
// ES6 section 20.3 Date Objects

pub unsafe fn set_local_date_value(
    isolate: *mut Isolate,
    date: DirectHandle<JSDate>,
    mut time_val: f64,
) -> TaggedObject {
    if time_val >= -DateCache::MAX_TIME_BEFORE_UTC_IN_MS as f64
        && time_val <= DateCache::MAX_TIME_BEFORE_UTC_IN_MS as f64
    {
        time_val = DateCache::to_utc(Isolate::date_cache(isolate), rt::f64_to_isize(time_val)) as f64;
        if DateCache::try_time_clip(&raw mut time_val) {
            JSDate::set_value_isolate(date.arrow().arrow().arrow(), isolate, time_val);
            return FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                time_val,
            )
            .deref_2()
            .base;
        }
    }
    JSDate::set_nan_value(date.arrow().arrow().arrow());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base)
}

pub unsafe fn set_date_value(isolate: *mut Isolate, date: DirectHandle<JSDate>, mut time_val: f64) -> TaggedObject {
    if DateCache::try_time_clip(&raw mut time_val) {
        JSDate::set_value_isolate(date.arrow().arrow().arrow(), isolate, time_val);
        return FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            time_val,
        )
        .deref_2()
        .base;
    }
    JSDate::set_nan_value(date.arrow().arrow().arrow());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-date-constructor
    pub unsafe fn DateConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-date-constructor
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_constructor(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_constructor(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if is_undefined(args.new_target().deref_heap_object()) {
        let mut time_val = JSDate::current_time_value(isolate) as f64;
        rt::object!(SmallVector<i8, 128>, buffer = to_date_string(time_val, Isolate::date_cache(isolate), ToDateStringMode::LocalDateAndTime));
        return_result_or_failure_2!(
            isolate,
            Factory::new_string_from_utf8(
                Isolate::factory(isolate),
                string_view::with_value(SmallVector::data_mut(buffer), SmallVector::size(buffer)),
                AllocationType::Young
            ),
            String
        );
    }
    // [Construct]
    let argc = args.length().wrapping_sub(1);
    let target = DirectHandle::from_handle(args.target());
    let new_target =
        DirectHandle::from_handle(cast::<JSReceiver, HeapObject, _, Handle<JSReceiver>>(args.new_target()));
    let mut time_val: f64;
    if argc == 0 {
        time_val = JSDate::current_time_value(isolate) as f64;
    } else if argc == 1 {
        let mut value = DirectHandle::from_handle(args.at::<Object>(1));
        if is_js_date(value.deref_object()) {
            time_val = JSDate::value(cast::<JSDate, Object, _, DirectHandle<JSDate>>(value).arrow().arrow().arrow());
        } else {
            assign_return_failure_on_exception!(
                isolate,
                &raw mut value,
                Object::to_primitive::<_, MaybeDirectHandle<Object>, _>(isolate, value, ToPrimitiveHint::Default)
            );
            if is_string(value.deref_object()) {
                time_val = parse_date_time_string(isolate, cast::<String, Object, _, _>(value));
            } else {
                assign_return_failure_on_exception_3!(
                    isolate,
                    &raw mut value,
                    Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, value)
                );
                time_val = Object::number_value_object(value.deref_object());
            }
        }
    } else {
        let mut year_object = DirectHandle::<Object>::new();
        if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(1))
            .to_direct_handle_2(&raw mut year_object)
        {
            rt::dcheck!(Isolate::has_exception(isolate));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let mut month_object = DirectHandle::<Object>::new();
        if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(2))
            .to_direct_handle_2(&raw mut month_object)
        {
            rt::dcheck!(Isolate::has_exception(isolate));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        let mut year = Object::number_value_object(year_object.deref_object());
        let month = Object::number_value_object(month_object.deref_object());
        let mut date: f64 = 1.0;
        let mut hours: f64 = 0.0;
        let mut minutes: f64 = 0.0;
        let mut seconds: f64 = 0.0;
        let mut ms: f64 = 0.0;
        if argc >= 3 {
            let mut date_object = DirectHandle::<Object>::new();
            if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(3))
                .to_direct_handle_2(&raw mut date_object)
            {
                rt::dcheck!(Isolate::has_exception(isolate));
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
            date = Object::number_value_object(date_object.deref_object());
            if argc >= 4 {
                let mut hours_object = DirectHandle::<Object>::new();
                if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(4))
                    .to_direct_handle_2(&raw mut hours_object)
                {
                    rt::dcheck!(Isolate::has_exception(isolate));
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
                hours = Object::number_value_object(hours_object.deref_object());
                if argc >= 5 {
                    let mut minutes_object = DirectHandle::<Object>::new();
                    if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(5))
                        .to_direct_handle_2(&raw mut minutes_object)
                    {
                        rt::dcheck!(Isolate::has_exception(isolate));
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                    minutes = Object::number_value_object(minutes_object.deref_object());
                    if argc >= 6 {
                        let mut seconds_object = DirectHandle::<Object>::new();
                        if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(6))
                            .to_direct_handle_2(&raw mut seconds_object)
                        {
                            rt::dcheck!(Isolate::has_exception(isolate));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                            );
                        }
                        seconds = Object::number_value_object(seconds_object.deref_object());
                        if argc >= 7 {
                            let mut ms_object = DirectHandle::<Object>::new();
                            if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(
                                isolate,
                                args.at::<Object>(7),
                            )
                            .to_direct_handle_2(&raw mut ms_object)
                            {
                                rt::dcheck!(Isolate::has_exception(isolate));
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                                );
                            }
                            ms = Object::number_value_object(ms_object.deref_object());
                        }
                    }
                }
            }
        }
        if !isnan_f64(year) {
            let y = double_to_integer(year);
            if 0.0 <= y && y <= 99.0 {
                year = 1.9e03 + y;
            }
        }
        let day = make_day(year, month, date);
        let time = make_time(hours, minutes, seconds, ms);
        time_val = make_date(day, time);
        if time_val >= -DateCache::MAX_TIME_BEFORE_UTC_IN_MS as f64
            && time_val <= DateCache::MAX_TIME_BEFORE_UTC_IN_MS as f64
        {
            time_val = DateCache::to_utc(Isolate::date_cache(isolate), rt::f64_to_isize(time_val)) as f64;
        } else {
            time_val = f64::NAN;
        }
    }
    return_result_or_failure!(isolate, JSDate::make(isolate, target, new_target, time_val), JSDate);
}

impl CppBuiltin {
    /// ES6 section 20.3.3.1 Date.now ( )
    pub unsafe fn DateNow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.3.1 Date.now ( )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_now(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_now(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase::<Factory>::new_number_from_int64::<{ AllocationType::Young as u8 }, Isolate>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        JSDate::current_time_value(isolate),
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    /// ES6 section 20.3.3.2 Date.parse ( string )
    pub unsafe fn DateParse(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.3.2 Date.parse ( string )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_parse(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_parse(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::<String>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut string,
        Object::to_string::<_, MaybeHandle<String>, _>(isolate, args.at_or_undefined(isolate, 1))
    );
    FactoryBase::<Factory>::new_number_young(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        parse_date_time_string(isolate, string),
    )
    .deref_2()
    .base
}

impl CppBuiltin {
    /// ES6 section 20.3.3.4 Date.UTC (year,month,date,hours,minutes,seconds,ms)
    pub unsafe fn DateUTC(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.3.4 Date.UTC (year,month,date,hours,minutes,seconds,ms)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_utc(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_utc(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc = args.length().wrapping_sub(1);
    let mut year: f64 = f64::NAN;
    let mut month: f64 = 0.0;
    let mut date: f64 = 1.0;
    let mut hours: f64 = 0.0;
    let mut minutes: f64 = 0.0;
    let mut seconds: f64 = 0.0;
    let mut ms: f64 = 0.0;
    if argc >= 1 {
        let mut year_object = DirectHandle::<Object>::new();
        if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(1))
            .to_direct_handle_2(&raw mut year_object)
        {
            rt::dcheck!(Isolate::has_exception(isolate));
            return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
        }
        year = Object::number_value_object(year_object.deref_object());
        if argc >= 2 {
            let mut month_object = DirectHandle::<Object>::new();
            if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(2))
                .to_direct_handle_2(&raw mut month_object)
            {
                rt::dcheck!(Isolate::has_exception(isolate));
                return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
            }
            month = Object::number_value_object(month_object.deref_object());
            if argc >= 3 {
                let mut date_object = DirectHandle::<Object>::new();
                if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(3))
                    .to_direct_handle_2(&raw mut date_object)
                {
                    rt::dcheck!(Isolate::has_exception(isolate));
                    return TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                    );
                }
                date = Object::number_value_object(date_object.deref_object());
                if argc >= 4 {
                    let mut hours_object = DirectHandle::<Object>::new();
                    if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(4))
                        .to_direct_handle_2(&raw mut hours_object)
                    {
                        rt::dcheck!(Isolate::has_exception(isolate));
                        return TaggedObject::from_tagged_impl(
                            ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                        );
                    }
                    hours = Object::number_value_object(hours_object.deref_object());
                    if argc >= 5 {
                        let mut minutes_object = DirectHandle::<Object>::new();
                        if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(isolate, args.at::<Object>(5))
                            .to_direct_handle_2(&raw mut minutes_object)
                        {
                            rt::dcheck!(Isolate::has_exception(isolate));
                            return TaggedObject::from_tagged_impl(
                                ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                            );
                        }
                        minutes = Object::number_value_object(minutes_object.deref_object());
                        if argc >= 6 {
                            let mut seconds_object = DirectHandle::<Object>::new();
                            if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(
                                isolate,
                                args.at::<Object>(6),
                            )
                            .to_direct_handle_2(&raw mut seconds_object)
                            {
                                rt::dcheck!(Isolate::has_exception(isolate));
                                return TaggedObject::from_tagged_impl(
                                    ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                                );
                            }
                            seconds = Object::number_value_object(seconds_object.deref_object());
                            if argc >= 7 {
                                let mut ms_object = DirectHandle::<Object>::new();
                                if !Object::to_number::<_, MaybeHandle<Number>, Handle<Number>>(
                                    isolate,
                                    args.at::<Object>(7),
                                )
                                .to_direct_handle_2(&raw mut ms_object)
                                {
                                    rt::dcheck!(Isolate::has_exception(isolate));
                                    return TaggedObject::from_tagged_impl(
                                        ReadOnlyRoots::from_isolate(isolate).exception().base.base.base,
                                    );
                                }
                                ms = Object::number_value_object(ms_object.deref_object());
                            }
                        }
                    }
                }
            }
        }
    }
    if !isnan_f64(year) {
        let y = double_to_integer(year);
        if 0.0 <= y && y <= 99.0 {
            year = 1.9e03 + y;
        }
    }
    let day = make_day(year, month, date);
    let time = make_time(hours, minutes, seconds, ms);
    let mut value = make_date(day, time);
    if DateCache::try_time_clip(&raw mut value) {
        return FactoryBase::<Factory>::new_number_young(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
            .deref_2()
            .base;
    }
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.20 Date.prototype.setDate ( date )
    pub unsafe fn DatePrototypeSetDate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.20 Date.prototype.setDate ( date )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_date(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_date(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setDate".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let mut value = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut value,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, value)
    );
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
    let days = DateCache::days_from_time(local_time_ms);
    let time_within_day = DateCache::time_in_day(local_time_ms, days);
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    DateCache::year_month_day_from_days(
        Isolate::date_cache(isolate),
        days,
        &raw mut year,
        &raw mut month,
        &raw mut day,
    );
    time_val = make_date(
        make_day(year as f64, month as f64, Object::number_value_object(value.deref_object())),
        time_within_day as f64,
    );
    set_local_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.21 Date.prototype.setFullYear (year, month, date)
    pub unsafe fn DatePrototypeSetFullYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.21 Date.prototype.setFullYear (year, month, date)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_full_year(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_full_year(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setFullYear".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut year = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut year,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, year)
    );
    let year_double = Object::number_value_object(year.deref_object());
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.arrow().arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.arrow().arrow()));
        let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
        let days = DateCache::days_from_time(local_time_ms);
        time_within_day = DateCache::time_in_day(local_time_ms, days);
        let mut year_int: i32 = 0;
        let mut month_int: i32 = 0;
        let mut day_int: i32 = 0;
        DateCache::year_month_day_from_days(
            Isolate::date_cache(isolate),
            days,
            &raw mut year_int,
            &raw mut month_int,
            &raw mut day_int,
        );
        month_double = month_int as f64;
        day_double = day_int as f64;
    }
    if argc >= 2 {
        let mut month = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut month,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, month)
        );
        month_double = Object::number_value_object(month.deref_object());
        if argc >= 3 {
            let mut day = DirectHandle::from_handle(args.at::<Object>(3));
            assign_return_failure_on_exception_3!(
                isolate,
                &raw mut day,
                Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, day)
            );
            day_double = Object::number_value_object(day.deref_object());
        }
    }
    let time_val = make_date(make_day(year_double, month_double, day_double), time_within_day as f64);
    set_local_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.22 Date.prototype.setHours(hour, min, sec, ms)
    pub unsafe fn DatePrototypeSetHours(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.22 Date.prototype.setHours(hour, min, sec, ms)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_hours(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_hours(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setHours".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut hour = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut hour,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, hour)
    );
    let h = Object::number_value_object(hour.deref_object());
    let mut m = optional::<f64>::new_f64();
    let mut s = optional::<f64>::new_f64();
    let mut milli = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut min = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut min,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, min)
        );
        m = optional::from_value(Object::number_value_object(min.deref_object()));
        if argc >= 3 {
            let mut sec = DirectHandle::from_handle(args.at::<Object>(3));
            assign_return_failure_on_exception_3!(
                isolate,
                &raw mut sec,
                Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, sec)
            );
            s = optional::from_value(Object::number_value_object(sec.deref_object()));
            if argc >= 4 {
                let mut ms = DirectHandle::from_handle(args.at::<Object>(4));
                assign_return_failure_on_exception_3!(
                    isolate,
                    &raw mut ms,
                    Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
                );
                milli = optional::from_value(Object::number_value_object(ms.deref_object()));
            }
        }
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::days_from_time(local_time_ms);
    let time_within_day = DateCache::time_in_day(local_time_ms, day);
    time_val = make_date(
        day as f64,
        make_time(
            h,
            optional::value_or_2(&raw const m, &mut (time_within_day / (60 * 1000) % 60)),
            optional::value_or_2(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional::value_or_2(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    set_local_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.23 Date.prototype.setMilliseconds(ms)
    pub unsafe fn DatePrototypeSetMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.23 Date.prototype.setMilliseconds(ms)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_milliseconds(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_milliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setMilliseconds".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let mut ms = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut ms,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
    );
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::days_from_time(local_time_ms);
    let time_within_day = DateCache::time_in_day(local_time_ms, day);
    let h = time_within_day / (60 * 60 * 1000);
    let m = time_within_day / (60 * 1000) % 60;
    let s = time_within_day / 1000 % 60;
    time_val =
        make_date(day as f64, make_time(h as f64, m as f64, s as f64, Object::number_value_object(ms.deref_object())));
    set_local_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.24 Date.prototype.setMinutes ( min, sec, ms )
    pub unsafe fn DatePrototypeSetMinutes(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.24 Date.prototype.setMinutes ( min, sec, ms )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_minutes(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_minutes(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setMinutes".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut min = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut min,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, min)
    );
    let mut s = optional::<f64>::new_f64();
    let mut milli = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut sec = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut sec,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, sec)
        );
        s = optional::from_value(Object::number_value_object(sec.deref_object()));
        if argc >= 3 {
            let mut ms = DirectHandle::from_handle(args.at::<Object>(3));
            assign_return_failure_on_exception_3!(
                isolate,
                &raw mut ms,
                Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
            );
            milli = optional::from_value(Object::number_value_object(ms.deref_object()));
        }
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::days_from_time(local_time_ms);
    let time_within_day = DateCache::time_in_day(local_time_ms, day);
    let h = time_within_day / (60 * 60 * 1000);
    let m = Object::number_value_object(min.deref_object());
    time_val = make_date(
        day as f64,
        make_time(
            h as f64,
            m,
            optional::value_or_2(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional::value_or_2(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    set_local_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.25 Date.prototype.setMonth ( month, date )
    pub unsafe fn DatePrototypeSetMonth(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.25 Date.prototype.setMonth ( month, date )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_month(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_month(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setMonth".as_ptr(),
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
    let this_date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut month = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(this_date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut month,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, month)
    );
    let mut dt = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut date = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut date,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, date)
        );
        dt = optional::from_value(Object::number_value_object(date.deref_object()));
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
    let days = DateCache::days_from_time(local_time_ms);
    let time_within_day = DateCache::time_in_day(local_time_ms, days);
    let mut year: i32 = 0;
    let mut unused: i32 = 0;
    let mut day: i32 = 0;
    DateCache::year_month_day_from_days(
        Isolate::date_cache(isolate),
        days,
        &raw mut year,
        &raw mut unused,
        &raw mut day,
    );
    let m = Object::number_value_object(month.deref_object());
    time_val =
        make_date(make_day(year as f64, m, optional::value_or_2(&raw const dt, &raw mut day)), time_within_day as f64);
    set_local_date_value(isolate, DirectHandle::from_handle(this_date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.26 Date.prototype.setSeconds ( sec, ms )
    pub unsafe fn DatePrototypeSetSeconds(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.26 Date.prototype.setSeconds ( sec, ms )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_seconds(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_seconds(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setSeconds".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut sec = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut sec,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, sec)
    );
    let mut milli = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut ms = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut ms,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
        );
        milli = optional::from_value(Object::number_value_object(ms.deref_object()));
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::days_from_time(local_time_ms);
    let time_within_day = DateCache::time_in_day(local_time_ms, day);
    let h = time_within_day / (60 * 60 * 1000);
    let m = (time_within_day / (60 * 1000) % 60) as f64;
    let s = Object::number_value_object(sec.deref_object());
    time_val = make_date(
        day as f64,
        make_time(h as f64, m, s, optional::value_or_2(&raw const milli, &mut (time_within_day % 1000))),
    );
    set_local_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.27 Date.prototype.setTime ( time )
    pub unsafe fn DatePrototypeSetTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.27 Date.prototype.setTime ( time )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_time(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_time(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setTime".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let mut value = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut value,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, value)
    );
    let value_double = Object::number_value_object(value.deref_object());
    // Don't use set_date_value here, since we might already have a tagged value for
    // the time, and we don't want to reallocate it.
    let mut clipped_value = value_double;
    if DateCache::try_time_clip(&raw mut clipped_value) {
        JSDate::set_value_isolate(date.arrow().arrow(), isolate, clipped_value);
        // If the clipping didn't change the value (i.e. the value was already an
        // integer), we can reuse the incoming value for the return value.
        // Otherwise, we have to allocate a new value. Make sure to use
        // same_number_value so that -0 is _not_ treated as equal to the 0.
        if Object::same_number_value(clipped_value, value_double) {
            return value.deref_object();
        }
        return FactoryBase::<Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            clipped_value,
        )
        .deref_2()
        .base;
    }
    JSDate::set_nan_value(date.arrow().arrow());
    TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.28 Date.prototype.setUTCDate ( date )
    pub unsafe fn DatePrototypeSetUTCDate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.28 Date.prototype.setUTCDate ( date )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_utc_date(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_utc_date(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCDate".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let mut value = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut value,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, value)
    );
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let days = DateCache::days_from_time(time_ms);
    let time_within_day = DateCache::time_in_day(time_ms, days);
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    DateCache::year_month_day_from_days(
        Isolate::date_cache(isolate),
        days,
        &raw mut year,
        &raw mut month,
        &raw mut day,
    );
    time_val = make_date(
        make_day(year as f64, month as f64, Object::number_value_object(value.deref_object())),
        time_within_day as f64,
    );
    set_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.29 Date.prototype.setUTCFullYear (year, month, date)
    pub unsafe fn DatePrototypeSetUTCFullYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.29 Date.prototype.setUTCFullYear (year, month, date)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_utc_full_year(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_utc_full_year(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCFullYear".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut year = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut year,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, year)
    );
    let year_double = Object::number_value_object(year.deref_object());
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.arrow().arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.arrow().arrow()));
        let days = DateCache::days_from_time(time_ms);
        time_within_day = DateCache::time_in_day(time_ms, days);
        let mut year_int: i32 = 0;
        let mut month_int: i32 = 0;
        let mut day_int: i32 = 0;
        DateCache::year_month_day_from_days(
            Isolate::date_cache(isolate),
            days,
            &raw mut year_int,
            &raw mut month_int,
            &raw mut day_int,
        );
        month_double = month_int as f64;
        day_double = day_int as f64;
    }
    if argc >= 2 {
        let mut month = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut month,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, month)
        );
        month_double = Object::number_value_object(month.deref_object());
        if argc >= 3 {
            let mut day = DirectHandle::from_handle(args.at::<Object>(3));
            assign_return_failure_on_exception_3!(
                isolate,
                &raw mut day,
                Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, day)
            );
            day_double = Object::number_value_object(day.deref_object());
        }
    }
    let time_val = make_date(make_day(year_double, month_double, day_double), time_within_day as f64);
    set_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.30 Date.prototype.setUTCHours(hour, min, sec, ms)
    pub unsafe fn DatePrototypeSetUTCHours(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.30 Date.prototype.setUTCHours(hour, min, sec, ms)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_utc_hours(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_utc_hours(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCHours".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut hour = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut hour,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, hour)
    );
    let h = Object::number_value_object(hour.deref_object());
    let mut m = optional::<f64>::new_f64();
    let mut s = optional::<f64>::new_f64();
    let mut milli = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut min = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut min,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, min)
        );
        m = optional::from_value(Object::number_value_object(min.deref_object()));
        if argc >= 3 {
            let mut sec = DirectHandle::from_handle(args.at::<Object>(3));
            assign_return_failure_on_exception_3!(
                isolate,
                &raw mut sec,
                Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, sec)
            );
            s = optional::from_value(Object::number_value_object(sec.deref_object()));
            if argc >= 4 {
                let mut ms = DirectHandle::from_handle(args.at::<Object>(4));
                assign_return_failure_on_exception_3!(
                    isolate,
                    &raw mut ms,
                    Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
                );
                milli = optional::from_value(Object::number_value_object(ms.deref_object()));
            }
        }
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::days_from_time(time_ms);
    let time_within_day = DateCache::time_in_day(time_ms, day);
    time_val = make_date(
        day as f64,
        make_time(
            h,
            optional::value_or_2(&raw const m, &mut (time_within_day / (60 * 1000) % 60)),
            optional::value_or_2(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional::value_or_2(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    set_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.31 Date.prototype.setUTCMilliseconds(ms)
    pub unsafe fn DatePrototypeSetUTCMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.31 Date.prototype.setUTCMilliseconds(ms)
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_utc_milliseconds(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_utc_milliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCMilliseconds".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let mut ms = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut ms,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
    );
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::days_from_time(time_ms);
    let time_within_day = DateCache::time_in_day(time_ms, day);
    let h = time_within_day / (60 * 60 * 1000);
    let m = time_within_day / (60 * 1000) % 60;
    let s = time_within_day / 1000 % 60;
    time_val =
        make_date(day as f64, make_time(h as f64, m as f64, s as f64, Object::number_value_object(ms.deref_object())));
    set_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.32 Date.prototype.setUTCMinutes ( min, sec, ms )
    pub unsafe fn DatePrototypeSetUTCMinutes(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.32 Date.prototype.setUTCMinutes ( min, sec, ms )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_utc_minutes(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_utc_minutes(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCMinutes".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut min = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut min,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, min)
    );
    let mut s = optional::<f64>::new_f64();
    let mut milli = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut sec = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut sec,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, sec)
        );
        s = optional::from_value(Object::number_value_object(sec.deref_object()));
        if argc >= 3 {
            let mut ms = DirectHandle::from_handle(args.at::<Object>(3));
            assign_return_failure_on_exception_3!(
                isolate,
                &raw mut ms,
                Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
            );
            milli = optional::from_value(Object::number_value_object(ms.deref_object()));
        }
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::days_from_time(time_ms);
    let time_within_day = DateCache::time_in_day(time_ms, day);
    let h = time_within_day / (60 * 60 * 1000);
    let m = Object::number_value_object(min.deref_object());
    time_val = make_date(
        day as f64,
        make_time(
            h as f64,
            m,
            optional::value_or_2(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional::value_or_2(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    set_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.31 Date.prototype.setUTCMonth ( month, date )
    pub unsafe fn DatePrototypeSetUTCMonth(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.31 Date.prototype.setUTCMonth ( month, date )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_utc_month(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_utc_month(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCMonth".as_ptr(),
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
    let this_date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut month = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(this_date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut month,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, month)
    );
    let mut dt = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut date = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut date,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, date)
        );
        dt = optional::from_value(Object::number_value_object(date.deref_object()));
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let days = DateCache::days_from_time(time_ms);
    let time_within_day = DateCache::time_in_day(time_ms, days);
    let mut year: i32 = 0;
    let mut unused: i32 = 0;
    let mut day: i32 = 0;
    DateCache::year_month_day_from_days(
        Isolate::date_cache(isolate),
        days,
        &raw mut year,
        &raw mut unused,
        &raw mut day,
    );
    let m = Object::number_value_object(month.deref_object());
    time_val =
        make_date(make_day(year as f64, m, optional::value_or_2(&raw const dt, &raw mut day)), time_within_day as f64);
    set_date_value(isolate, DirectHandle::from_handle(this_date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.34 Date.prototype.setUTCSeconds ( sec, ms )
    pub unsafe fn DatePrototypeSetUTCSeconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.34 Date.prototype.setUTCSeconds ( sec, ms )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_utc_seconds(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_utc_seconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCSeconds".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let argc = args.length().wrapping_sub(1);
    let mut sec = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    let mut time_val = JSDate::value(date.arrow().arrow());
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut sec,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, sec)
    );
    let mut milli = optional::<f64>::new_f64();
    if argc >= 2 {
        let mut ms = DirectHandle::from_handle(args.at::<Object>(2));
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut ms,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, ms)
        );
        milli = optional::from_value(Object::number_value_object(ms.deref_object()));
    }
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::days_from_time(time_ms);
    let time_within_day = DateCache::time_in_day(time_ms, day);
    let h = time_within_day / (60 * 60 * 1000);
    let m = (time_within_day / (60 * 1000) % 60) as f64;
    let s = Object::number_value_object(sec.deref_object());
    time_val = make_date(
        day as f64,
        make_time(h as f64, m, s, optional::value_or_2(&raw const milli, &mut (time_within_day % 1000))),
    );
    set_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.35 Date.prototype.toDateString ( )
    pub unsafe fn DatePrototypeToDateString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.35 Date.prototype.toDateString ( )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_date_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_date_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toDateString".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    rt::object!(SmallVector<i8, 128>, buffer = to_date_string(JSDate::value(date.arrow().arrow()), Isolate::date_cache(isolate), ToDateStringMode::LocalDate));
    return_result_or_failure_2!(
        isolate,
        Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            string_view::with_value(SmallVector::data_mut(buffer), SmallVector::size(buffer)),
            AllocationType::Young
        ),
        String
    );
}

impl CppBuiltin {
    /// ES6 section 20.3.4.36 Date.prototype.toISOString ( )
    pub unsafe fn DatePrototypeToISOString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.36 Date.prototype.toISOString ( )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_iso_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_iso_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toISOString".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let time_val = JSDate::value(date.arrow().arrow());
    if isnan_f64(time_val) {
        throw_new_error_return_failure!(isolate, new_range_error(MessageTemplate::InvalidTimeValue));
    }
    rt::object!(SmallVector<i8, 128>, buffer = to_date_string(time_val, Isolate::date_cache(isolate), ToDateStringMode::ISODateAndTime));
    return_result_or_failure_2!(
        isolate,
        Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            string_view::with_value(SmallVector::data_mut(buffer), SmallVector::size(buffer)),
            AllocationType::Young
        ),
        String
    );
}

impl CppBuiltin {
    /// ES6 section 20.3.4.41 Date.prototype.toString ( )
    pub unsafe fn DatePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.41 Date.prototype.toString ( )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toString".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    rt::object!(SmallVector<i8, 128>, buffer = to_date_string(JSDate::value(date.arrow().arrow()), Isolate::date_cache(isolate), ToDateStringMode::LocalDateAndTime));
    return_result_or_failure_2!(
        isolate,
        Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            string_view::with_value(SmallVector::data_mut(buffer), SmallVector::size(buffer)),
            AllocationType::Young
        ),
        String
    );
}

impl CppBuiltin {
    /// ES6 section 20.3.4.42 Date.prototype.toTimeString ( )
    pub unsafe fn DatePrototypeToTimeString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.42 Date.prototype.toTimeString ( )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_time_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_time_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toTimeString".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    rt::object!(SmallVector<i8, 128>, buffer = to_date_string(JSDate::value(date.arrow().arrow()), Isolate::date_cache(isolate), ToDateStringMode::LocalTime));
    return_result_or_failure_2!(
        isolate,
        Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            string_view::with_value(SmallVector::data_mut(buffer), SmallVector::size(buffer)),
            AllocationType::Young
        ),
        String
    );
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sup-date.prototype.tolocaledatestring
    pub unsafe fn DatePrototypeToLocaleDateString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-date.prototype.tolocaledatestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_locale_date_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_locale_date_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::DateToLocaleDateString);
    let method_name: *const i8 = c"Date.prototype.toLocaleDateString".as_ptr();
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    // method_name
    // date
    // locales
    // options
    // required
    // defaults
    let mut result = DirectHandle::<String>::new();
    if !JSDateTimeFormat::to_locale_date_time(
        isolate,
        DirectHandle::<Object>::from_handle_js_date(date),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        RequiredOption::Date,
        DefaultsOption::Date,
        method_name,
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sup-date.prototype.tolocalestring
    pub unsafe fn DatePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-date.prototype.tolocalestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_locale_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_locale_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::DateToLocaleString);
    let method_name: *const i8 = c"Date.prototype.toLocaleString".as_ptr();
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    // method_name
    // date
    // locales
    // options
    // required
    // defaults
    let mut result = DirectHandle::<String>::new();
    if !JSDateTimeFormat::to_locale_date_time(
        isolate,
        DirectHandle::<Object>::from_handle_js_date(date),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        RequiredOption::Any,
        DefaultsOption::All,
        method_name,
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sup-date.prototype.tolocaletimestring
    pub unsafe fn DatePrototypeToLocaleTimeString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-date.prototype.tolocaletimestring
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_locale_time_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_locale_time_string(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::count_usage(isolate, UseCounterFeature::DateToLocaleTimeString);
    let method_name: *const i8 = c"Date.prototype.toLocaleTimeString".as_ptr();
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    // method_name
    // date
    // locales
    // options
    // required
    // defaults
    let mut result = DirectHandle::<String>::new();
    if !JSDateTimeFormat::to_locale_date_time(
        isolate,
        DirectHandle::<Object>::from_handle_js_date(date),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 1)),
        DirectHandle::from_handle(args.at_or_undefined(isolate, 2)),
        RequiredOption::Time,
        DefaultsOption::Time,
        method_name,
    )
    .to(&raw mut result)
    {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).exception().base.base.base);
    }
    return TaggedObject::from_tagged_impl(result.deref().base.base);
}

impl CppBuiltin {
    /// ES6 section 20.3.4.43 Date.prototype.toUTCString ( )
    pub unsafe fn DatePrototypeToUTCString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.43 Date.prototype.toUTCString ( )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_utc_string(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_utc_string(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toUTCString".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    rt::object!(SmallVector<i8, 128>, buffer = to_date_string(JSDate::value(date.arrow().arrow()), Isolate::date_cache(isolate), ToDateStringMode::UTCDateAndTime));
    return_result_or_failure_2!(
        isolate,
        Factory::new_string_from_utf8(
            Isolate::factory(isolate),
            string_view::with_value(SmallVector::data_mut(buffer), SmallVector::size(buffer)),
            AllocationType::Young
        ),
        String
    );
}

impl CppBuiltin {
    /// ES6 section B.2.4.1 Date.prototype.getYear ( )
    pub unsafe fn DatePrototypeGetYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.4.1 Date.prototype.getYear ( )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_get_year(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_get_year(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.getYear".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let time_val = JSDate::value(date.arrow().arrow());
    if isnan_f64(time_val) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).nan_value().base.base.base);
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
    let days = DateCache::days_from_time(local_time_ms);
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    DateCache::year_month_day_from_days(
        Isolate::date_cache(isolate),
        days,
        &raw mut year,
        &raw mut month,
        &raw mut day,
    );
    TaggedObject::from_tagged_impl(Smi::from_int(year.wrapping_sub(1900)).base)
}

impl CppBuiltin {
    /// ES6 section B.2.4.2 Date.prototype.setYear ( year )
    pub unsafe fn DatePrototypeSetYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.4.2 Date.prototype.setYear ( year )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_set_year(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_set_year(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setYear".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    let mut year = DirectHandle::from_handle(args.at_or_undefined(isolate, 1));
    assign_return_failure_on_exception_3!(
        isolate,
        &raw mut year,
        Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, year)
    );
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut year_double = Object::number_value_object(year.deref_object());
    if !isnan_f64(year_double) {
        let mut year_int = double_to_integer(year_double);
        if 0.0 <= year_int && year_int <= 99.0 {
            year_double = 1900.0 + year_int;
        }
    }
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.arrow().arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.arrow().arrow()));
        let local_time_ms = DateCache::to_local(Isolate::date_cache(isolate), time_ms);
        let days = DateCache::days_from_time(local_time_ms);
        time_within_day = DateCache::time_in_day(local_time_ms, days);
        let mut year_int: i32 = 0;
        let mut month_int: i32 = 0;
        let mut day_int: i32 = 0;
        DateCache::year_month_day_from_days(
            Isolate::date_cache(isolate),
            days,
            &raw mut year_int,
            &raw mut month_int,
            &raw mut day_int,
        );
        month_double = month_int as f64;
        day_double = day_int as f64;
    }
    let time_val = make_date(make_day(year_double, month_double, day_double), time_within_day as f64);
    set_local_date_value(isolate, DirectHandle::from_handle(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.37 Date.prototype.toJSON ( key )
    pub unsafe fn DatePrototypeToJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.37 Date.prototype.toJSON ( key )
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_json(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_json(args: BuiltinArguments, isolate: *mut Isolate) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::from_handle(args.at_or_undefined(isolate, 0));
    let mut receiver_obj = DirectHandle::<JSReceiver>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut receiver_obj,
        Object::to_object_object_direct_handle(isolate, receiver, ptr::null())
    );
    let mut primitive = DirectHandle::<Object>::new();
    assign_return_failure_on_exception!(
        isolate,
        &raw mut primitive,
        Object::to_primitive_js_receiver(isolate, receiver_obj, ToPrimitiveHint::Number)
    );
    if is_number(primitive.deref_object()) && !isfinite_f64(Object::number_value_object(primitive.deref_object())) {
        return TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).null_value().base.base.base);
    } else {
        let name = DirectHandle::from_handle(FactoryBase::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            c"toISOString".as_ptr(),
            AllocationType::Young,
        ));
        let mut function = DirectHandle::<Object>::new();
        assign_return_failure_on_exception_2!(
            isolate,
            &raw mut function,
            Object::get_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_receiver(receiver_obj),
                DirectHandle::from_direct_handle(name)
            )
        );
        if !is_callable(function.deref_object()) {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_direct_handle(MessageTemplate::CalledNonCallable, name)
            );
        }
        return_result_or_failure_2!(
            isolate,
            Execution::call(
                isolate,
                function,
                DirectHandle::from_direct_handle_js_receiver(receiver_obj),
                ConstVector::new()
            )
        );
    }
}

impl CppBuiltin {
    /// https://tc39.es/proposal-temporal/#sec-date.prototype.totemporalinstant
    pub unsafe fn DatePrototypeToTemporalInstant(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-date.prototype.totemporalinstant
        rt::dcheck!(Isolate::context(isolate).base.is_null() || is_context_heap_object(Isolate::context(isolate).base));
        let args = BuiltinArguments::new(args_length, args_object);
        builtin_impl_date_prototype_to_temporal_instant(args, isolate).base.ptr()
    }
}

pub unsafe fn builtin_impl_date_prototype_to_temporal_instant(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> TaggedObject {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !is_js_date(args.receiver().deref_2().base) {
        return Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_2_args_js_any_handle(
                    Isolate::factory(isolate),
                    MessageTemplate::IncompatibleMethodReceiver,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toTemporalInstant".as_ptr(),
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
    let date = cast::<JSDate, JSAny, _, Handle<JSDate>>(args.receiver());
    // 1. Let t be ? thisTimeValue(this value).
    let mut t = DirectHandle::<BigInt>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut t,
        BigInt::from_number(
            isolate,
            DirectHandle::from_handle_number(FactoryBase::<Factory>::new_number_young(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                JSDate::value(date.arrow().arrow())
            ))
        )
    );
    // 2. Let ns be ? NumberToBigInt(t) × 10^6.
    let mut ns = DirectHandle::<BigInt>::new();
    assign_return_failure_on_exception_2!(
        isolate,
        &raw mut ns,
        BigInt::multiply(
            isolate,
            t,
            DirectHandle::from_handle(BigInt::from_int64::<Isolate, Factory>(isolate, 1000000, AllocationType::Young))
        )
    );
    // 3. Return ! CreateTemporalInstant(ns).
    TaggedObject::from_tagged_impl(
        create_temporal_instant_with_validity_check(isolate, ns).to_handle_checked().deref().base.base,
    )
}
