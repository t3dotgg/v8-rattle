// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-date.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::string_view::string_view;
use crate::src::base::small_vector::SmallVector_i8_128;
use crate::src::base::vector::Vector_const_DirectHandle_Object;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, to_primitive_hint};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__optional::optional::optional_f64;
use crate::src::date::date::{
    DateCache, MakeDate, MakeDay, MakeTime, ParseDateTimeString, ToDateString, to_date_string_mode,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_BigInt, DirectHandle_JSAny, DirectHandle_JSDate, DirectHandle_JSFunction, DirectHandle_JSReceiver,
    DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, HandleScope, Handle_Object, Handle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::numbers::conversions::DoubleToInteger;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    Cast_JSDate_JSAny_Handle, Cast_JSDate_Object_DirectHandle, Cast_JSReceiver_HeapObject_Handle,
    Cast_String__Object_DirectHandle,
};
use crate::src::objects::heap_object::{IsJSDate, IsString};
use crate::src::objects::js_date_time_format::{
    JSDateTimeFormat, js_date_time_format_defaults_option, js_date_time_format_required_option,
};
use crate::src::objects::js_objects::JSDate;
use crate::src::objects::js_temporal_objects::CreateTemporalInstantWithValidityCheck;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsCallable, Object};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::roots::roots::ReadOnlyRoots;

pub unsafe fn SetLocalDateValue(isolate: *mut Isolate, date: DirectHandle_JSDate, mut time_val: f64) -> Tagged_Object {
    if time_val >= -DateCache::kMaxTimeBeforeUTCInMs as f64 && time_val <= DateCache::kMaxTimeBeforeUTCInMs as f64 {
        time_val = DateCache::ToUTC(Isolate::date_cache(isolate), rt::f64_to_isize(time_val)) as f64;
        if DateCache::TryTimeClip(&raw mut time_val) {
            JSDate::SetValue(date.op_arrow().op_arrow().op_arrow(), isolate, time_val);
            return FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, time_val)
                .op_deref()
                .base;
        }
    }
    JSDate::SetNanValue(date.op_arrow().op_arrow().op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

pub unsafe fn SetDateValue(isolate: *mut Isolate, date: DirectHandle_JSDate, mut time_val: f64) -> Tagged_Object {
    if DateCache::TryTimeClip(&raw mut time_val) {
        JSDate::SetValue(date.op_arrow().op_arrow().op_arrow(), isolate, time_val);
        return FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, time_val)
            .op_deref()
            .base;
    }
    JSDate::SetNanValue(date.op_arrow().op_arrow().op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DateConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if IsUndefined_Tagged_HeapObject(BuiltinArguments::new_target(&raw const args).op_deref()) {
        let mut time_val = JSDate::CurrentTimeValue(isolate) as f64;
        rt::large!(buffer, SmallVector_i8_128);
        ToDateString(buffer, time_val, Isolate::date_cache(isolate), to_date_string_mode::kLocalDateAndTime);
        let _buffer = rt::guard(buffer);
        let mut result__ = Handle_String_::new();
        let isolate__ = isolate;
        if !Factory::NewStringFromUtf8(
            Isolate::factory(isolate),
            string_view::new_i8_ptr_usize(SmallVector_i8_128::data(buffer), SmallVector_i8_128::size(buffer)),
            allocation_type::kYoung,
        )
        .To_String_(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base);
    }
    // [Construct]
    let argc: i32 = args.length().wrapping_sub(1);
    let target = DirectHandle_JSFunction::new_JSFunction(BuiltinArguments::target(&raw const args));
    let new_target = DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_HeapObject_Handle(
        BuiltinArguments::new_target(&raw const args),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut time_val = 0.0f64;
    if argc == 0 {
        time_val = JSDate::CurrentTimeValue(isolate) as f64;
    } else if argc == 1 {
        let mut value = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 1));
        if IsJSDate(value.op_deref()) {
            time_val = JSDate::value(
                Cast_JSDate_Object_DirectHandle(value, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .op_arrow()
                    .op_arrow(),
            );
        } else {
            let isolate___2 = isolate;
            if !Object::ToPrimitive_Object_DirectHandle(isolate, value, to_primitive_hint::kDefault)
                .To_Object(&raw mut value)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
                );
            }
            if IsString(value.op_deref()) {
                time_val = ParseDateTimeString(
                    isolate,
                    Cast_String__Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
                );
            } else {
                let isolate___3 = isolate;
                if !Object::ToNumber_Object_DirectHandle(isolate, value).To_Object(&raw mut value) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
                    );
                }
                time_val = Object::NumberValue_Tagged_Object(value.op_deref());
            }
        }
    } else {
        let mut year_object = DirectHandle_Object::new();
        let isolate___4 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 1))
            .To_Object_DirectHandle_Object_ptr(&raw mut year_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
            );
        }
        let mut month_object = DirectHandle_Object::new();
        let isolate___5 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 2))
            .To_Object_DirectHandle_Object_ptr(&raw mut month_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
        let mut year = Object::NumberValue_Tagged_Object(year_object.op_deref());
        let month = Object::NumberValue_Tagged_Object(month_object.op_deref());
        let mut date: f64 = 1.0;
        let mut hours: f64 = 0.0;
        let mut minutes: f64 = 0.0;
        let mut seconds: f64 = 0.0;
        let mut ms: f64 = 0.0;
        if argc >= 3 {
            let mut date_object = DirectHandle_Object::new();
            let isolate___6 = isolate;
            if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 3))
                .To_Object_DirectHandle_Object_ptr(&raw mut date_object)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
                );
            }
            date = Object::NumberValue_Tagged_Object(date_object.op_deref());
            if argc >= 4 {
                let mut hours_object = DirectHandle_Object::new();
                let isolate___7 = isolate;
                if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 4))
                    .To_Object_DirectHandle_Object_ptr(&raw mut hours_object)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
                    );
                }
                hours = Object::NumberValue_Tagged_Object(hours_object.op_deref());
                if argc >= 5 {
                    let mut minutes_object = DirectHandle_Object::new();
                    let isolate___8 = isolate;
                    if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 5))
                        .To_Object_DirectHandle_Object_ptr(&raw mut minutes_object)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___8).exception().base.base.base,
                        );
                    }
                    minutes = Object::NumberValue_Tagged_Object(minutes_object.op_deref());
                    if argc >= 6 {
                        let mut seconds_object = DirectHandle_Object::new();
                        let isolate___9 = isolate;
                        if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 6))
                            .To_Object_DirectHandle_Object_ptr(&raw mut seconds_object)
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate___9).exception().base.base.base,
                            );
                        }
                        seconds = Object::NumberValue_Tagged_Object(seconds_object.op_deref());
                        if argc >= 7 {
                            let mut ms_object = DirectHandle_Object::new();
                            let isolate___10 = isolate;
                            if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 7))
                                .To_Object_DirectHandle_Object_ptr(&raw mut ms_object)
                            {
                                return Tagged_Object::new_TaggedImpl_1_usize(
                                    ReadOnlyRoots::new_Isolate_ptr(isolate___10).exception().base.base.base,
                                );
                            }
                            ms = Object::NumberValue_Tagged_Object(ms_object.op_deref());
                        }
                    }
                }
            }
        }
        if !isnan_f64(year) {
            let y = DoubleToInteger(year);
            if 0.0 <= y && y <= 99.0 {
                year = 1.9e03 + y;
            }
        }
        let day = MakeDay(year, month, date);
        let time = MakeTime(hours, minutes, seconds, ms);
        time_val = MakeDate(day, time);
        if time_val >= -DateCache::kMaxTimeBeforeUTCInMs as f64 && time_val <= DateCache::kMaxTimeBeforeUTCInMs as f64 {
            time_val = DateCache::ToUTC(Isolate::date_cache(isolate), rt::f64_to_isize(time_val)) as f64;
        } else {
            time_val = f64::NAN;
        }
    }
    let mut result___2 = DirectHandle_JSDate::new();
    let isolate___11 = isolate;
    if !JSDate::New(isolate, target, new_target, time_val).To_JSDate(&raw mut result___2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___11).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result___2.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DateNow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateNow(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateNow(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase_Factory::NewNumberFromInt64_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        JSDate::CurrentTimeValue(isolate),
    )
    .op_deref()
    .base
}

impl CppBuiltin {
    pub unsafe fn DateParse(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateParse(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateParse(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle_String_::new();
    let isolate__ = isolate;
    if !Object::ToString_Object_Handle(isolate, BuiltinArguments::atOrUndefined(&raw const args, isolate, 1))
        .To_String__DirectHandle_String__ptr(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    FactoryBase_Factory::NewNumber_0(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ParseDateTimeString(isolate, string),
    )
    .op_deref()
    .base
}

impl CppBuiltin {
    pub unsafe fn DateUTC(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateUTC(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateUTC(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let argc: i32 = args.length().wrapping_sub(1);
    let mut year: f64 = f64::NAN;
    let mut month: f64 = 0.0;
    let mut date: f64 = 1.0;
    let mut hours: f64 = 0.0;
    let mut minutes: f64 = 0.0;
    let mut seconds: f64 = 0.0;
    let mut ms: f64 = 0.0;
    if argc >= 1 {
        let mut year_object = DirectHandle_Object::new();
        let isolate__ = isolate;
        if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 1))
            .To_Object_DirectHandle_Object_ptr(&raw mut year_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
            );
        }
        year = Object::NumberValue_Tagged_Object(year_object.op_deref());
        if argc >= 2 {
            let mut month_object = DirectHandle_Object::new();
            let isolate___2 = isolate;
            if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 2))
                .To_Object_DirectHandle_Object_ptr(&raw mut month_object)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
                );
            }
            month = Object::NumberValue_Tagged_Object(month_object.op_deref());
            if argc >= 3 {
                let mut date_object = DirectHandle_Object::new();
                let isolate___3 = isolate;
                if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 3))
                    .To_Object_DirectHandle_Object_ptr(&raw mut date_object)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
                    );
                }
                date = Object::NumberValue_Tagged_Object(date_object.op_deref());
                if argc >= 4 {
                    let mut hours_object = DirectHandle_Object::new();
                    let isolate___4 = isolate;
                    if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 4))
                        .To_Object_DirectHandle_Object_ptr(&raw mut hours_object)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                        );
                    }
                    hours = Object::NumberValue_Tagged_Object(hours_object.op_deref());
                    if argc >= 5 {
                        let mut minutes_object = DirectHandle_Object::new();
                        let isolate___5 = isolate;
                        if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 5))
                            .To_Object_DirectHandle_Object_ptr(&raw mut minutes_object)
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
                            );
                        }
                        minutes = Object::NumberValue_Tagged_Object(minutes_object.op_deref());
                        if argc >= 6 {
                            let mut seconds_object = DirectHandle_Object::new();
                            let isolate___6 = isolate;
                            if !Object::ToNumber_Object_Handle(isolate, BuiltinArguments::at_Object(&raw const args, 6))
                                .To_Object_DirectHandle_Object_ptr(&raw mut seconds_object)
                            {
                                return Tagged_Object::new_TaggedImpl_1_usize(
                                    ReadOnlyRoots::new_Isolate_ptr(isolate___6).exception().base.base.base,
                                );
                            }
                            seconds = Object::NumberValue_Tagged_Object(seconds_object.op_deref());
                            if argc >= 7 {
                                let mut ms_object = DirectHandle_Object::new();
                                let isolate___7 = isolate;
                                if !Object::ToNumber_Object_Handle(
                                    isolate,
                                    BuiltinArguments::at_Object(&raw const args, 7),
                                )
                                .To_Object_DirectHandle_Object_ptr(&raw mut ms_object)
                                {
                                    return Tagged_Object::new_TaggedImpl_1_usize(
                                        ReadOnlyRoots::new_Isolate_ptr(isolate___7).exception().base.base.base,
                                    );
                                }
                                ms = Object::NumberValue_Tagged_Object(ms_object.op_deref());
                            }
                        }
                    }
                }
            }
        }
    }
    if !isnan_f64(year) {
        let y = DoubleToInteger(year);
        if 0.0 <= y && y <= 99.0 {
            year = 1.9e03 + y;
        }
    }
    let day = MakeDay(year, month, date);
    let time = MakeTime(hours, minutes, seconds, ms);
    let mut value = MakeDate(day, time);
    if DateCache::TryTimeClip(&raw mut value) {
        return FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, value)
            .op_deref()
            .base;
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetDate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetDate(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetDate(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setDate".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut value = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, value).To_Object(&raw mut value) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
    let days = DateCache::DaysFromTime(local_time_ms);
    let time_within_day = DateCache::TimeInDay(local_time_ms, days);
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    DateCache::YearMonthDayFromDays(Isolate::date_cache(isolate), days, &raw mut year, &raw mut month, &raw mut day);
    time_val = MakeDate(
        MakeDay(year as f64, month as f64, Object::NumberValue_Tagged_Object(value.op_deref())),
        time_within_day as f64,
    );
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetFullYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetFullYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetFullYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setFullYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut year = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, year).To_Object(&raw mut year) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let year_double = Object::NumberValue_Tagged_Object(year.op_deref());
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.op_arrow().op_arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.op_arrow().op_arrow()));
        let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
        let days = DateCache::DaysFromTime(local_time_ms);
        time_within_day = DateCache::TimeInDay(local_time_ms, days);
        let mut year_int: i32 = 0;
        let mut month_int: i32 = 0;
        let mut day_int: i32 = 0;
        DateCache::YearMonthDayFromDays(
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
        let mut month = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, month).To_Object(&raw mut month) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        month_double = Object::NumberValue_Tagged_Object(month.op_deref());
        if argc >= 3 {
            let mut day = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 3));
            let isolate___4 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, day).To_Object(&raw mut day) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                );
            }
            day_double = Object::NumberValue_Tagged_Object(day.op_deref());
        }
    }
    let time_val = MakeDate(MakeDay(year_double, month_double, day_double), time_within_day as f64);
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetHours(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetHours(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetHours(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setHours".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut hour = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, hour).To_Object(&raw mut hour) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let h = Object::NumberValue_Tagged_Object(hour.op_deref());
    let mut m = optional_f64::new();
    let mut s = optional_f64::new();
    let mut milli = optional_f64::new();
    if argc >= 2 {
        let mut min = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, min).To_Object(&raw mut min) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        m = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(min.op_deref()));
        if argc >= 3 {
            let mut sec = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 3));
            let isolate___4 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, sec).To_Object(&raw mut sec) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                );
            }
            s = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(sec.op_deref()));
            if argc >= 4 {
                let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 4));
                let isolate___5 = isolate;
                if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
                    );
                }
                milli = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(ms.op_deref()));
            }
        }
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::DaysFromTime(local_time_ms);
    let time_within_day = DateCache::TimeInDay(local_time_ms, day);
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h,
            optional_f64::value_or_i32_const(&raw const m, &mut (time_within_day / (60 * 1000) % 60)),
            optional_f64::value_or_i32_const(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional_f64::value_or_i32_const(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetMilliseconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setMilliseconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::DaysFromTime(local_time_ms);
    let time_within_day = DateCache::TimeInDay(local_time_ms, day);
    let h: i32 = time_within_day / (60 * 60 * 1000);
    let m: i32 = time_within_day / (60 * 1000) % 60;
    let s: i32 = time_within_day / 1000 % 60;
    time_val =
        MakeDate(day as f64, MakeTime(h as f64, m as f64, s as f64, Object::NumberValue_Tagged_Object(ms.op_deref())));
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetMinutes(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetMinutes(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetMinutes(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setMinutes".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut min = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, min).To_Object(&raw mut min) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut s = optional_f64::new();
    let mut milli = optional_f64::new();
    if argc >= 2 {
        let mut sec = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, sec).To_Object(&raw mut sec) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        s = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(sec.op_deref()));
        if argc >= 3 {
            let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 3));
            let isolate___4 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                );
            }
            milli = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(ms.op_deref()));
        }
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::DaysFromTime(local_time_ms);
    let time_within_day = DateCache::TimeInDay(local_time_ms, day);
    let h: i32 = time_within_day / (60 * 60 * 1000);
    let m = Object::NumberValue_Tagged_Object(min.op_deref());
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h as f64,
            m,
            optional_f64::value_or_i32_const(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional_f64::value_or_i32_const(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetMonth(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetMonth(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetMonth(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setMonth".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let this_date =
        Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut month = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(this_date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, month).To_Object(&raw mut month) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut dt = optional_f64::new();
    if argc >= 2 {
        let mut date = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, date).To_Object(&raw mut date) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        dt = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(date.op_deref()));
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
    let days = DateCache::DaysFromTime(local_time_ms);
    let time_within_day = DateCache::TimeInDay(local_time_ms, days);
    let mut year: i32 = 0;
    let mut unused: i32 = 0;
    let mut day: i32 = 0;
    DateCache::YearMonthDayFromDays(Isolate::date_cache(isolate), days, &raw mut year, &raw mut unused, &raw mut day);
    let m = Object::NumberValue_Tagged_Object(month.op_deref());
    time_val = MakeDate(
        MakeDay(year as f64, m, optional_f64::value_or_i32_ref(&raw const dt, &raw mut day)),
        time_within_day as f64,
    );
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(this_date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetSeconds(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetSeconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetSeconds(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setSeconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut sec = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, sec).To_Object(&raw mut sec) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut milli = optional_f64::new();
    if argc >= 2 {
        let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        milli = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(ms.op_deref()));
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
    let day = DateCache::DaysFromTime(local_time_ms);
    let time_within_day = DateCache::TimeInDay(local_time_ms, day);
    let h: i32 = time_within_day / (60 * 60 * 1000);
    let m = (time_within_day / (60 * 1000) % 60) as f64;
    let s = Object::NumberValue_Tagged_Object(sec.op_deref());
    time_val = MakeDate(
        day as f64,
        MakeTime(h as f64, m, s, optional_f64::value_or_i32_const(&raw const milli, &mut (time_within_day % 1000))),
    );
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetTime(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetTime(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setTime".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut value = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, value).To_Object(&raw mut value) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let value_double = Object::NumberValue_Tagged_Object(value.op_deref());
    // Don't use SetDateValue here, since we might already have a tagged value for
    // the time, and we don't want to reallocate it.
    let mut clipped_value = value_double;
    if DateCache::TryTimeClip(&raw mut clipped_value) {
        JSDate::SetValue(date.op_arrow().op_arrow(), isolate, clipped_value);
        // If the clipping didn't change the value (i.e. the value was already an
        // integer), we can reuse the incoming value for the return value.
        // Otherwise, we have to allocate a new value. Make sure to use
        // SameNumberValue so that -0 is _not_ treated as equal to the 0.
        if Object::SameNumberValue(clipped_value, value_double) {
            return value.op_deref();
        }
        return FactoryBase_Factory::NewNumber_0(Isolate::factory(isolate) as *mut FactoryBase_Factory, clipped_value)
            .op_deref()
            .base;
    }
    JSDate::SetNanValue(date.op_arrow().op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetUTCDate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCDate(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCDate(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setUTCDate".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut value = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, value).To_Object(&raw mut value) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let days = DateCache::DaysFromTime(time_ms);
    let time_within_day = DateCache::TimeInDay(time_ms, days);
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    DateCache::YearMonthDayFromDays(Isolate::date_cache(isolate), days, &raw mut year, &raw mut month, &raw mut day);
    time_val = MakeDate(
        MakeDay(year as f64, month as f64, Object::NumberValue_Tagged_Object(value.op_deref())),
        time_within_day as f64,
    );
    SetDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetUTCFullYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCFullYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCFullYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setUTCFullYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut year = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, year).To_Object(&raw mut year) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let year_double = Object::NumberValue_Tagged_Object(year.op_deref());
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.op_arrow().op_arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.op_arrow().op_arrow()));
        let days = DateCache::DaysFromTime(time_ms);
        time_within_day = DateCache::TimeInDay(time_ms, days);
        let mut year_int: i32 = 0;
        let mut month_int: i32 = 0;
        let mut day_int: i32 = 0;
        DateCache::YearMonthDayFromDays(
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
        let mut month = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, month).To_Object(&raw mut month) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        month_double = Object::NumberValue_Tagged_Object(month.op_deref());
        if argc >= 3 {
            let mut day = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 3));
            let isolate___4 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, day).To_Object(&raw mut day) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                );
            }
            day_double = Object::NumberValue_Tagged_Object(day.op_deref());
        }
    }
    let time_val = MakeDate(MakeDay(year_double, month_double, day_double), time_within_day as f64);
    SetDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetUTCHours(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCHours(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCHours(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setUTCHours".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut hour = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, hour).To_Object(&raw mut hour) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let h = Object::NumberValue_Tagged_Object(hour.op_deref());
    let mut m = optional_f64::new();
    let mut s = optional_f64::new();
    let mut milli = optional_f64::new();
    if argc >= 2 {
        let mut min = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, min).To_Object(&raw mut min) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        m = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(min.op_deref()));
        if argc >= 3 {
            let mut sec = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 3));
            let isolate___4 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, sec).To_Object(&raw mut sec) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                );
            }
            s = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(sec.op_deref()));
            if argc >= 4 {
                let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 4));
                let isolate___5 = isolate;
                if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
                    );
                }
                milli = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(ms.op_deref()));
            }
        }
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::DaysFromTime(time_ms);
    let time_within_day = DateCache::TimeInDay(time_ms, day);
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h,
            optional_f64::value_or_i32_const(&raw const m, &mut (time_within_day / (60 * 1000) % 60)),
            optional_f64::value_or_i32_const(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional_f64::value_or_i32_const(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetUTCMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCMilliseconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setUTCMilliseconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::DaysFromTime(time_ms);
    let time_within_day = DateCache::TimeInDay(time_ms, day);
    let h: i32 = time_within_day / (60 * 60 * 1000);
    let m: i32 = time_within_day / (60 * 1000) % 60;
    let s: i32 = time_within_day / 1000 % 60;
    time_val =
        MakeDate(day as f64, MakeTime(h as f64, m as f64, s as f64, Object::NumberValue_Tagged_Object(ms.op_deref())));
    SetDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetUTCMinutes(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCMinutes(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCMinutes(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setUTCMinutes".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut min = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, min).To_Object(&raw mut min) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut s = optional_f64::new();
    let mut milli = optional_f64::new();
    if argc >= 2 {
        let mut sec = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, sec).To_Object(&raw mut sec) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        s = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(sec.op_deref()));
        if argc >= 3 {
            let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 3));
            let isolate___4 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate___4).exception().base.base.base,
                );
            }
            milli = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(ms.op_deref()));
        }
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::DaysFromTime(time_ms);
    let time_within_day = DateCache::TimeInDay(time_ms, day);
    let h: i32 = time_within_day / (60 * 60 * 1000);
    let m = Object::NumberValue_Tagged_Object(min.op_deref());
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h as f64,
            m,
            optional_f64::value_or_i32_const(&raw const s, &mut (time_within_day / 1000 % 60)),
            optional_f64::value_or_i32_const(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetUTCMonth(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCMonth(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCMonth(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setUTCMonth".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let this_date =
        Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut month = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(this_date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, month).To_Object(&raw mut month) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut dt = optional_f64::new();
    if argc >= 2 {
        let mut date = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, date).To_Object(&raw mut date) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        dt = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(date.op_deref()));
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let days = DateCache::DaysFromTime(time_ms);
    let time_within_day = DateCache::TimeInDay(time_ms, days);
    let mut year: i32 = 0;
    let mut unused: i32 = 0;
    let mut day: i32 = 0;
    DateCache::YearMonthDayFromDays(Isolate::date_cache(isolate), days, &raw mut year, &raw mut unused, &raw mut day);
    let m = Object::NumberValue_Tagged_Object(month.op_deref());
    time_val = MakeDate(
        MakeDay(year as f64, m, optional_f64::value_or_i32_ref(&raw const dt, &raw mut day)),
        time_within_day as f64,
    );
    SetDateValue(isolate, DirectHandle_JSDate::new_JSDate(this_date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetUTCSeconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCSeconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCSeconds(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setUTCSeconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let argc: i32 = args.length().wrapping_sub(1);
    let mut sec = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let mut time_val = JSDate::value(date.op_arrow().op_arrow());
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, sec).To_Object(&raw mut sec) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut milli = optional_f64::new();
    if argc >= 2 {
        let mut ms = DirectHandle_Object::new_Object(BuiltinArguments::at_Object(&raw const args, 2));
        let isolate___3 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, ms).To_Object(&raw mut ms) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        milli = optional_f64::new_f64_0(Object::NumberValue_Tagged_Object(ms.op_deref()));
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::DaysFromTime(time_ms);
    let time_within_day = DateCache::TimeInDay(time_ms, day);
    let h: i32 = time_within_day / (60 * 60 * 1000);
    let m = (time_within_day / (60 * 1000) % 60) as f64;
    let s = Object::NumberValue_Tagged_Object(sec.op_deref());
    time_val = MakeDate(
        day as f64,
        MakeTime(h as f64, m, s, optional_f64::value_or_i32_const(&raw const milli, &mut (time_within_day % 1000))),
    );
    SetDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToDateString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToDateString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToDateString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.toDateString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    rt::large!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.op_arrow().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kLocalDate,
    );
    let _buffer = rt::guard(buffer);
    let mut result__ = Handle_String_::new();
    let isolate___2 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        string_view::new_i8_ptr_usize(SmallVector_i8_128::data(buffer), SmallVector_i8_128::size(buffer)),
        allocation_type::kYoung,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToISOString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToISOString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToISOString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.toISOString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let time_val = JSDate::value(date.op_arrow().op_arrow());
    if isnan_f64(time_val) {
        let isolate___2 = isolate;
        return Isolate::Throw(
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
    }
    rt::large!(buffer, SmallVector_i8_128);
    ToDateString(buffer, time_val, Isolate::date_cache(isolate), to_date_string_mode::kISODateAndTime);
    let _buffer = rt::guard(buffer);
    let mut result__ = Handle_String_::new();
    let isolate___3 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        string_view::new_i8_ptr_usize(SmallVector_i8_128::data(buffer), SmallVector_i8_128::size(buffer)),
        allocation_type::kYoung,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.toString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    rt::large!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.op_arrow().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kLocalDateAndTime,
    );
    let _buffer = rt::guard(buffer);
    let mut result__ = Handle_String_::new();
    let isolate___2 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        string_view::new_i8_ptr_usize(SmallVector_i8_128::data(buffer), SmallVector_i8_128::size(buffer)),
        allocation_type::kYoung,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToTimeString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToTimeString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToTimeString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.toTimeString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    rt::large!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.op_arrow().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kLocalTime,
    );
    let _buffer = rt::guard(buffer);
    let mut result__ = Handle_String_::new();
    let isolate___2 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        string_view::new_i8_ptr_usize(SmallVector_i8_128::data(buffer), SmallVector_i8_128::size(buffer)),
        allocation_type::kYoung,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToLocaleDateString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToLocaleDateString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToLocaleDateString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateToLocaleDateString);
    let method_name: *const i8 = c"Date.prototype.toLocaleDateString".as_ptr();
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !JSDateTimeFormat::ToLocaleDateTime(
        isolate,
        DirectHandle_Object::new_JSDate(date),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2)),
        js_date_time_format_required_option::kDate,
        js_date_time_format_defaults_option::kDate,
        method_name,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToLocaleString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToLocaleString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateToLocaleString);
    let method_name: *const i8 = c"Date.prototype.toLocaleString".as_ptr();
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !JSDateTimeFormat::ToLocaleDateTime(
        isolate,
        DirectHandle_Object::new_JSDate(date),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2)),
        js_date_time_format_required_option::kAny,
        js_date_time_format_defaults_option::kAll,
        method_name,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToLocaleTimeString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToLocaleTimeString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToLocaleTimeString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateToLocaleTimeString);
    let method_name: *const i8 = c"Date.prototype.toLocaleTimeString".as_ptr();
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut result__ = DirectHandle_String_::new();
    let isolate___2 = isolate;
    if !JSDateTimeFormat::ToLocaleDateTime(
        isolate,
        DirectHandle_Object::new_JSDate(date),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1)),
        DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 2)),
        js_date_time_format_required_option::kTime,
        js_date_time_format_defaults_option::kTime,
        method_name,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToUTCString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToUTCString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToUTCString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.toUTCString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    rt::large!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.op_arrow().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kUTCDateAndTime,
    );
    let _buffer = rt::guard(buffer);
    let mut result__ = Handle_String_::new();
    let isolate___2 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        string_view::new_i8_ptr_usize(SmallVector_i8_128::data(buffer), SmallVector_i8_128::size(buffer)),
        allocation_type::kYoung,
    )
    .To_String_(&raw mut result__)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result__.op_deref().base.base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeGetYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeGetYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeGetYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.getYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let time_val = JSDate::value(date.op_arrow().op_arrow());
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
    let days = DateCache::DaysFromTime(local_time_ms);
    let mut year: i32 = 0;
    let mut month: i32 = 0;
    let mut day: i32 = 0;
    DateCache::YearMonthDayFromDays(Isolate::date_cache(isolate), days, &raw mut year, &raw mut month, &raw mut day);
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(year.wrapping_sub(1900)).base)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeSetYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.setYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    let mut year = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 1));
    let isolate___2 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, year).To_Object(&raw mut year) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut year_double = Object::NumberValue_Tagged_Object(year.op_deref());
    if !isnan_f64(year_double) {
        let mut year_int = DoubleToInteger(year_double);
        if 0.0 <= year_int && year_int <= 99.0 {
            year_double = 1900.0 + year_int;
        }
    }
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.op_arrow().op_arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.op_arrow().op_arrow()));
        let local_time_ms = DateCache::ToLocal(Isolate::date_cache(isolate), time_ms);
        let days = DateCache::DaysFromTime(local_time_ms);
        time_within_day = DateCache::TimeInDay(local_time_ms, days);
        let mut year_int: i32 = 0;
        let mut month_int: i32 = 0;
        let mut day_int: i32 = 0;
        DateCache::YearMonthDayFromDays(
            Isolate::date_cache(isolate),
            days,
            &raw mut year_int,
            &raw mut month_int,
            &raw mut day_int,
        );
        month_double = month_int as f64;
        day_double = day_int as f64;
    }
    let time_val = MakeDate(MakeDay(year_double, month_double, day_double), time_within_day as f64);
    SetLocalDateValue(isolate, DirectHandle_JSDate::new_JSDate(date), time_val)
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToJson(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToJson(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle_Object::new_Object(BuiltinArguments::atOrUndefined(&raw const args, isolate, 0));
    let mut receiver_obj = DirectHandle_JSReceiver::new();
    let isolate__ = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, receiver, std::ptr::null::<i8>())
        .To_JSReceiver(&raw mut receiver_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate__).exception().base.base.base,
        );
    }
    let mut primitive = DirectHandle_Object::new();
    let isolate___2 = isolate;
    if !Object::ToPrimitive_JSReceiver_DirectHandle(isolate, receiver_obj, to_primitive_hint::kNumber)
        .To_Object(&raw mut primitive)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    if IsNumber(primitive.op_deref()) && !isfinite_f64(Object::NumberValue_Tagged_Object(primitive.op_deref())) {
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base)
    } else {
        let name = DirectHandle_String_::new_String_(FactoryBase_Factory::NewStringFromAsciiChecked(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            c"toISOString".as_ptr(),
            allocation_type::kYoung,
        ));
        let mut function = DirectHandle_Object::new();
        let isolate___3 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle_JSAny::new_JSReceiver_DirectHandle_JSReceiver(receiver_obj),
            DirectHandle_Name::new_String__DirectHandle_String_(name),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut function)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
            );
        }
        if !IsCallable(function.op_deref()) {
            let isolate___4 = isolate;
            return Isolate::Throw(
                isolate___4,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewTypeError_DirectHandle_String_(
                        Isolate::factory(isolate___4),
                        message_template::kCalledNonCallable,
                        name,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let mut result__ = Handle_Object::new();
        let isolate___5 = isolate;
        if !Execution::Call(
            isolate,
            function,
            DirectHandle_Object::new_JSReceiver_DirectHandle_JSReceiver(receiver_obj),
            Vector_const_DirectHandle_Object::new(),
        )
        .To_Object(&raw mut result__)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate___5).exception().base.base.base,
            );
        }
        result__.op_deref()
    }
}

impl CppBuiltin {
    pub unsafe fn DatePrototypeToTemporalInstant(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToTemporalInstant(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToTemporalInstant(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(BuiltinArguments::receiver(&raw const args).op_deref().base) {
        let isolate__ = isolate;
        return Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String__Handle_JSAny(
                    Isolate::factory(isolate__),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase_Factory::NewStringFromAsciiChecked(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        c"Date.prototype.toTemporalInstant".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    BuiltinArguments::receiver(&raw const args),
                )
                .op_deref()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date = Cast_JSDate_JSAny_Handle(BuiltinArguments::receiver(&raw const args), SourceLocation::CurrentIfDebug());
    // 1. Let t be ? thisTimeValue(this value).
    let mut t = DirectHandle_BigInt::new();
    let isolate___2 = isolate;
    if !BigInt::FromNumber(
        isolate,
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumber_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            JSDate::value(date.op_arrow().op_arrow()),
        )),
    )
    .To_BigInt_DirectHandle_BigInt_ptr(&raw mut t)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___2).exception().base.base.base,
        );
    }
    // 2. Let ns be ? NumberToBigInt(t) × 10^6.
    let mut ns = DirectHandle_BigInt::new();
    let isolate___3 = isolate;
    if !BigInt::Multiply(
        isolate,
        t,
        DirectHandle_BigInt::new_BigInt(BigInt::FromInt64_Isolate(isolate, 1000000, allocation_type::kYoung)),
    )
    .To_BigInt_DirectHandle_BigInt_ptr(&raw mut ns)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate___3).exception().base.base.base,
        );
    }
    // 3. Return ! CreateTemporalInstant(ns).
    Tagged_Object::new_TaggedImpl_1_usize(
        CreateTemporalInstantWithValidityCheck(isolate, ns).ToHandleChecked().op_deref().base.base,
    )
}
