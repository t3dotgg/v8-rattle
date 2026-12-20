// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-date.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isfinite_f64, isnan_f64};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::src::base::small_vector::SmallVector_i8_128;
use crate::src::base::vector::base_Vector_d161b;
use crate::src::builtins::builtins::CppBuiltin;
use crate::src::builtins::builtins_utils::BuiltinArguments;
use crate::src::common::globals::{allocation_type, to_primitive_hint};
use crate::src::common::message_template::message_template;
use crate::src::date::date::{
    DateCache, MakeDate, MakeDay, MakeTime, ParseDateTimeString, ToDateString, to_date_string_mode,
};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::numbers::conversions::DoubleToInteger;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d4b93};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::{HeapObject, IsJSDate, IsString};
use crate::src::objects::js_date_time_format::{
    JSDateTimeFormat, js_date_time_format_defaults_option, js_date_time_format_required_option,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_objects::{JSDate, JSReceiver};
use crate::src::objects::js_temporal_objects::CreateTemporalInstantWithValidityCheck;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsCallable, Object};
use crate::src::objects::oddball_predicates::IsUndefined_Tagged_HeapObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::src::roots::roots::ReadOnlyRoots;

// -----------------------------------------------------------------------------
// ES6 section 20.3 Date Objects

pub unsafe fn SetLocalDateValue(isolate: *mut Isolate, date: DirectHandle<JSDate>, mut time_val: f64) -> Tagged_Object {
    if time_val >= -DateCache::kMaxTimeBeforeUTCInMs as f64 && time_val <= DateCache::kMaxTimeBeforeUTCInMs as f64 {
        time_val = DateCache::ToUTC(Isolate::date_cache(isolate), rt::f64_to_isize(time_val)) as f64;
        if DateCache::TryTimeClip(&raw mut time_val) {
            JSDate::SetValue(date.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, time_val);
            return FactoryBase::<Factory>::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                time_val,
            )
            .internal_op_deref_const_fd519()
            .base;
        }
    }
    JSDate::SetNanValue(date.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

pub unsafe fn SetDateValue(isolate: *mut Isolate, date: DirectHandle<JSDate>, mut time_val: f64) -> Tagged_Object {
    if DateCache::TryTimeClip(&raw mut time_val) {
        JSDate::SetValue(date.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, time_val);
        return FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            time_val,
        )
        .internal_op_deref_const_fd519()
        .base;
    }
    JSDate::SetNanValue(date.op_arrow().internal_op_arrow_const_e867b().op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma262/#sec-date-constructor
    pub unsafe fn DateConstructor(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/ecma262/#sec-date-constructor
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateConstructor(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if IsUndefined_Tagged_HeapObject(args.new_target().internal_op_deref_const_34859()) {
        let mut time_val = JSDate::CurrentTimeValue(isolate) as f64;
        rt::local!(buffer, SmallVector_i8_128);
        ToDateString(buffer, time_val, Isolate::date_cache(isolate), to_date_string_mode::kLocalDateAndTime);
        let _buffer = rt::guard(buffer);
        let mut result = Handle::<String_>::new();
        let isolate_2 = isolate;
        if !Factory::NewStringFromUtf8(
            Isolate::factory(isolate),
            basic_string_view::<i8, char_traits_i8>::new_T(
                SmallVector_i8_128::data(buffer),
                SmallVector_i8_128::size(buffer),
            ),
            allocation_type::kYoung,
        )
        .internal_To_T_const_80_722a3(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        return Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base);
    }
    // [Construct]
    let argc = args.length().wrapping_sub(1);
    let target = DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target());
    let new_target = DirectHandle::<JSReceiver>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
        HeapObject,
        JSReceiver,
    >(
        args.new_target(),
        SourceLocation::CurrentIfDebug(),
    ));
    let mut time_val: f64;
    if argc == 0 {
        time_val = JSDate::CurrentTimeValue(isolate) as f64;
    } else if argc == 1 {
        let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(1));
        if IsJSDate(value.internal_op_deref_const_1a7e3()) {
            time_val = JSDate::value(
                internal_Cast_T_SourceLocation_520_cef79::<Object, JSDate>(value, SourceLocation::CurrentIfDebug())
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
            );
        } else {
            let isolate_3 = isolate;
            if !Object::ToPrimitive_Object_DirectHandle(isolate, value, to_primitive_hint::kDefault)
                .internal_To_T_const_289_0bbc7(&raw mut value)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
                );
            }
            if IsString(value.internal_op_deref_const_1a7e3()) {
                time_val = ParseDateTimeString(
                    isolate,
                    internal_Cast_T_SourceLocation_520_cef79::<Object, String_>(
                        value,
                        SourceLocation::CurrentIfDebug(),
                    ),
                );
            } else {
                let isolate_4 = isolate;
                if !Object::ToNumber_Object_DirectHandle(isolate, value)
                    .internal_To_T_const_289_76f8d::<Object>(&raw mut value)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
                    );
                }
                time_val = Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3());
            }
        }
    } else {
        let mut year_object = DirectHandle::<Object>::new();
        let isolate_5 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(1))
            .internal_To_T_const_85_94851::<Object>(&raw mut year_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
            );
        }
        let mut month_object = DirectHandle::<Object>::new();
        let isolate_6 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(2))
            .internal_To_T_const_85_94851::<Object>(&raw mut month_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
        let mut year = Object::NumberValue_Tagged_Object(year_object.internal_op_deref_const_1a7e3());
        let month = Object::NumberValue_Tagged_Object(month_object.internal_op_deref_const_1a7e3());
        let mut date: f64 = 1.0;
        let mut hours: f64 = 0.0;
        let mut minutes: f64 = 0.0;
        let mut seconds: f64 = 0.0;
        let mut ms: f64 = 0.0;
        if argc >= 3 {
            let mut date_object = DirectHandle::<Object>::new();
            let isolate_7 = isolate;
            if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(3))
                .internal_To_T_const_85_94851::<Object>(&raw mut date_object)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
                );
            }
            date = Object::NumberValue_Tagged_Object(date_object.internal_op_deref_const_1a7e3());
            if argc >= 4 {
                let mut hours_object = DirectHandle::<Object>::new();
                let isolate_8 = isolate;
                if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(4))
                    .internal_To_T_const_85_94851::<Object>(&raw mut hours_object)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_8).exception().base.base.base,
                    );
                }
                hours = Object::NumberValue_Tagged_Object(hours_object.internal_op_deref_const_1a7e3());
                if argc >= 5 {
                    let mut minutes_object = DirectHandle::<Object>::new();
                    let isolate_9 = isolate;
                    if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(5))
                        .internal_To_T_const_85_94851::<Object>(&raw mut minutes_object)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_9).exception().base.base.base,
                        );
                    }
                    minutes = Object::NumberValue_Tagged_Object(minutes_object.internal_op_deref_const_1a7e3());
                    if argc >= 6 {
                        let mut seconds_object = DirectHandle::<Object>::new();
                        let isolate_10 = isolate;
                        if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(6))
                            .internal_To_T_const_85_94851::<Object>(&raw mut seconds_object)
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate_10).exception().base.base.base,
                            );
                        }
                        seconds = Object::NumberValue_Tagged_Object(seconds_object.internal_op_deref_const_1a7e3());
                        if argc >= 7 {
                            let mut ms_object = DirectHandle::<Object>::new();
                            let isolate_11 = isolate;
                            if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(7))
                                .internal_To_T_const_85_94851::<Object>(&raw mut ms_object)
                            {
                                return Tagged_Object::new_TaggedImpl_1_usize(
                                    ReadOnlyRoots::new_Isolate_ptr(isolate_11).exception().base.base.base,
                                );
                            }
                            ms = Object::NumberValue_Tagged_Object(ms_object.internal_op_deref_const_1a7e3());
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
    let mut result_2 = DirectHandle::<JSDate>::new();
    let isolate_12 = isolate;
    if !JSDate::New(isolate, target, new_target, time_val).internal_To_T_const_289_0bbc7(&raw mut result_2) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_12).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result_2.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.3.1 Date.now ( )
    pub unsafe fn DateNow(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.3.1 Date.now ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateNow(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateNow(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    FactoryBase::<Factory>::NewNumberFromInt64_0(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        JSDate::CurrentTimeValue(isolate),
    )
    .internal_op_deref_const_8c205()
    .base
}

impl CppBuiltin {
    /// ES6 section 20.3.3.2 Date.parse ( string )
    pub unsafe fn DateParse(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.3.2 Date.parse ( string )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateParse(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateParse(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut string = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !Object::ToString_Object_Handle(isolate, args.atOrUndefined(isolate, 1))
        .internal_To_T_const_85_50569(&raw mut string)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    FactoryBase::<Factory>::NewNumber::<0>(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        ParseDateTimeString(isolate, string),
    )
    .internal_op_deref_const_fd519()
    .base
}

impl CppBuiltin {
    /// ES6 section 20.3.3.4 Date.UTC (year,month,date,hours,minutes,seconds,ms)
    pub unsafe fn DateUTC(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.3.4 Date.UTC (year,month,date,hours,minutes,seconds,ms)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DateUTC(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DateUTC(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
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
        let isolate_2 = isolate;
        if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(1))
            .internal_To_T_const_85_94851::<Object>(&raw mut year_object)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
            );
        }
        year = Object::NumberValue_Tagged_Object(year_object.internal_op_deref_const_1a7e3());
        if argc >= 2 {
            let mut month_object = DirectHandle::<Object>::new();
            let isolate_3 = isolate;
            if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(2))
                .internal_To_T_const_85_94851::<Object>(&raw mut month_object)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
                );
            }
            month = Object::NumberValue_Tagged_Object(month_object.internal_op_deref_const_1a7e3());
            if argc >= 3 {
                let mut date_object = DirectHandle::<Object>::new();
                let isolate_4 = isolate;
                if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(3))
                    .internal_To_T_const_85_94851::<Object>(&raw mut date_object)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
                    );
                }
                date = Object::NumberValue_Tagged_Object(date_object.internal_op_deref_const_1a7e3());
                if argc >= 4 {
                    let mut hours_object = DirectHandle::<Object>::new();
                    let isolate_5 = isolate;
                    if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(4))
                        .internal_To_T_const_85_94851::<Object>(&raw mut hours_object)
                    {
                        return Tagged_Object::new_TaggedImpl_1_usize(
                            ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                        );
                    }
                    hours = Object::NumberValue_Tagged_Object(hours_object.internal_op_deref_const_1a7e3());
                    if argc >= 5 {
                        let mut minutes_object = DirectHandle::<Object>::new();
                        let isolate_6 = isolate;
                        if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(5))
                            .internal_To_T_const_85_94851::<Object>(&raw mut minutes_object)
                        {
                            return Tagged_Object::new_TaggedImpl_1_usize(
                                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                            );
                        }
                        minutes = Object::NumberValue_Tagged_Object(minutes_object.internal_op_deref_const_1a7e3());
                        if argc >= 6 {
                            let mut seconds_object = DirectHandle::<Object>::new();
                            let isolate_7 = isolate;
                            if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(6))
                                .internal_To_T_const_85_94851::<Object>(&raw mut seconds_object)
                            {
                                return Tagged_Object::new_TaggedImpl_1_usize(
                                    ReadOnlyRoots::new_Isolate_ptr(isolate_7).exception().base.base.base,
                                );
                            }
                            seconds = Object::NumberValue_Tagged_Object(seconds_object.internal_op_deref_const_1a7e3());
                            if argc >= 7 {
                                let mut ms_object = DirectHandle::<Object>::new();
                                let isolate_8 = isolate;
                                if !Object::ToNumber_Object_Handle(isolate, args.at::<Object>(7))
                                    .internal_To_T_const_85_94851::<Object>(&raw mut ms_object)
                                {
                                    return Tagged_Object::new_TaggedImpl_1_usize(
                                        ReadOnlyRoots::new_Isolate_ptr(isolate_8).exception().base.base.base,
                                    );
                                }
                                ms = Object::NumberValue_Tagged_Object(ms_object.internal_op_deref_const_1a7e3());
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
        return FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
            .internal_op_deref_const_fd519()
            .base;
    }
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.20 Date.prototype.setDate ( date )
    pub unsafe fn DatePrototypeSetDate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.20 Date.prototype.setDate ( date )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetDate(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetDate(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setDate".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, value).internal_To_T_const_289_76f8d::<Object>(&raw mut value) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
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
        MakeDay(year as f64, month as f64, Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3())),
        time_within_day as f64,
    );
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.21 Date.prototype.setFullYear (year, month, date)
    pub unsafe fn DatePrototypeSetFullYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.21 Date.prototype.setFullYear (year, month, date)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetFullYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetFullYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setFullYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut year = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, year).internal_To_T_const_289_76f8d::<Object>(&raw mut year) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let year_double = Object::NumberValue_Tagged_Object(year.internal_op_deref_const_1a7e3());
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.internal_op_arrow_const_e867b().op_arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()));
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
        let mut month = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, month).internal_To_T_const_289_76f8d::<Object>(&raw mut month)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        month_double = Object::NumberValue_Tagged_Object(month.internal_op_deref_const_1a7e3());
        if argc >= 3 {
            let mut day = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
            let isolate_5 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, day).internal_To_T_const_289_76f8d::<Object>(&raw mut day)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                );
            }
            day_double = Object::NumberValue_Tagged_Object(day.internal_op_deref_const_1a7e3());
        }
    }
    let time_val = MakeDate(MakeDay(year_double, month_double, day_double), time_within_day as f64);
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.22 Date.prototype.setHours(hour, min, sec, ms)
    pub unsafe fn DatePrototypeSetHours(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.22 Date.prototype.setHours(hour, min, sec, ms)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetHours(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetHours(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setHours".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut hour = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, hour).internal_To_T_const_289_76f8d::<Object>(&raw mut hour) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let h = Object::NumberValue_Tagged_Object(hour.internal_op_deref_const_1a7e3());
    let mut m = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    let mut s = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    let mut milli = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut min = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, min).internal_To_T_const_289_76f8d::<Object>(&raw mut min) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        m = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            min.internal_op_deref_const_1a7e3(),
        ));
        if argc >= 3 {
            let mut sec = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
            let isolate_5 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, sec).internal_To_T_const_289_76f8d::<Object>(&raw mut sec)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                );
            }
            s = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
                sec.internal_op_deref_const_1a7e3(),
            ));
            if argc >= 4 {
                let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(4));
                let isolate_6 = isolate;
                if !Object::ToNumber_Object_DirectHandle(isolate, ms)
                    .internal_To_T_const_289_76f8d::<Object>(&raw mut ms)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                    );
                }
                milli = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
                    ms.internal_op_deref_const_1a7e3(),
                ));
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
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(
                &raw const m,
                &mut (time_within_day / (60 * 1000) % 60),
            ),
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const s, &mut (time_within_day / 1000 % 60)),
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.23 Date.prototype.setMilliseconds(ms)
    pub unsafe fn DatePrototypeSetMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.23 Date.prototype.setMilliseconds(ms)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetMilliseconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setMilliseconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, ms).internal_To_T_const_289_76f8d::<Object>(&raw mut ms) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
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
    let h = time_within_day / (60 * 60 * 1000);
    let m = time_within_day / (60 * 1000) % 60;
    let s = time_within_day / 1000 % 60;
    time_val = MakeDate(
        day as f64,
        MakeTime(h as f64, m as f64, s as f64, Object::NumberValue_Tagged_Object(ms.internal_op_deref_const_1a7e3())),
    );
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.24 Date.prototype.setMinutes ( min, sec, ms )
    pub unsafe fn DatePrototypeSetMinutes(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.24 Date.prototype.setMinutes ( min, sec, ms )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetMinutes(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetMinutes(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setMinutes".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut min = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, min).internal_To_T_const_289_76f8d::<Object>(&raw mut min) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut s = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    let mut milli = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut sec = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, sec).internal_To_T_const_289_76f8d::<Object>(&raw mut sec) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        s = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            sec.internal_op_deref_const_1a7e3(),
        ));
        if argc >= 3 {
            let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
            let isolate_5 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, ms).internal_To_T_const_289_76f8d::<Object>(&raw mut ms) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                );
            }
            milli = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
                ms.internal_op_deref_const_1a7e3(),
            ));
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
    let h = time_within_day / (60 * 60 * 1000);
    let m = Object::NumberValue_Tagged_Object(min.internal_op_deref_const_1a7e3());
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h as f64,
            m,
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const s, &mut (time_within_day / 1000 % 60)),
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.25 Date.prototype.setMonth ( month, date )
    pub unsafe fn DatePrototypeSetMonth(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.25 Date.prototype.setMonth ( month, date )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetMonth(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetMonth(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setMonth".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let this_date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut month = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(this_date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, month).internal_To_T_const_289_76f8d::<Object>(&raw mut month) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut dt = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut date = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, date).internal_To_T_const_289_76f8d::<Object>(&raw mut date) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        dt = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            date.internal_op_deref_const_1a7e3(),
        ));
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
    let m = Object::NumberValue_Tagged_Object(month.internal_op_deref_const_1a7e3());
    time_val = MakeDate(
        MakeDay(year as f64, m, __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const dt, &raw mut day)),
        time_within_day as f64,
    );
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(this_date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.26 Date.prototype.setSeconds ( sec, ms )
    pub unsafe fn DatePrototypeSetSeconds(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.26 Date.prototype.setSeconds ( sec, ms )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetSeconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetSeconds(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setSeconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut sec = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, sec).internal_To_T_const_289_76f8d::<Object>(&raw mut sec) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut milli = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, ms).internal_To_T_const_289_76f8d::<Object>(&raw mut ms) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        milli = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            ms.internal_op_deref_const_1a7e3(),
        ));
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
    let h = time_within_day / (60 * 60 * 1000);
    let m = (time_within_day / (60 * 1000) % 60) as f64;
    let s = Object::NumberValue_Tagged_Object(sec.internal_op_deref_const_1a7e3());
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h as f64,
            m,
            s,
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.27 Date.prototype.setTime ( time )
    pub unsafe fn DatePrototypeSetTime(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.27 Date.prototype.setTime ( time )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetTime(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetTime(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setTime".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, value).internal_To_T_const_289_76f8d::<Object>(&raw mut value) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let value_double = Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3());
    // Don't use SetDateValue here, since we might already have a tagged value for
    // the time, and we don't want to reallocate it.
    let mut clipped_value = value_double;
    if DateCache::TryTimeClip(&raw mut clipped_value) {
        JSDate::SetValue(date.internal_op_arrow_const_e867b().op_arrow(), isolate, clipped_value);
        // If the clipping didn't change the value (i.e. the value was already an
        // integer), we can reuse the incoming value for the return value.
        // Otherwise, we have to allocate a new value. Make sure to use
        // SameNumberValue so that -0 is _not_ treated as equal to the 0.
        if Object::SameNumberValue(clipped_value, value_double) {
            return value.internal_op_deref_const_1a7e3();
        }
        return FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            clipped_value,
        )
        .internal_op_deref_const_fd519()
        .base;
    }
    JSDate::SetNanValue(date.internal_op_arrow_const_e867b().op_arrow());
    Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.28 Date.prototype.setUTCDate ( date )
    pub unsafe fn DatePrototypeSetUTCDate(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.28 Date.prototype.setUTCDate ( date )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCDate(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCDate(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCDate".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut value = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, value).internal_To_T_const_289_76f8d::<Object>(&raw mut value) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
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
        MakeDay(year as f64, month as f64, Object::NumberValue_Tagged_Object(value.internal_op_deref_const_1a7e3())),
        time_within_day as f64,
    );
    SetDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.29 Date.prototype.setUTCFullYear (year, month, date)
    pub unsafe fn DatePrototypeSetUTCFullYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.29 Date.prototype.setUTCFullYear (year, month, date)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCFullYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCFullYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCFullYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut year = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, year).internal_To_T_const_289_76f8d::<Object>(&raw mut year) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let year_double = Object::NumberValue_Tagged_Object(year.internal_op_deref_const_1a7e3());
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.internal_op_arrow_const_e867b().op_arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()));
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
        let mut month = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, month).internal_To_T_const_289_76f8d::<Object>(&raw mut month)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        month_double = Object::NumberValue_Tagged_Object(month.internal_op_deref_const_1a7e3());
        if argc >= 3 {
            let mut day = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
            let isolate_5 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, day).internal_To_T_const_289_76f8d::<Object>(&raw mut day)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                );
            }
            day_double = Object::NumberValue_Tagged_Object(day.internal_op_deref_const_1a7e3());
        }
    }
    let time_val = MakeDate(MakeDay(year_double, month_double, day_double), time_within_day as f64);
    SetDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.30 Date.prototype.setUTCHours(hour, min, sec, ms)
    pub unsafe fn DatePrototypeSetUTCHours(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.30 Date.prototype.setUTCHours(hour, min, sec, ms)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCHours(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCHours(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCHours".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut hour = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, hour).internal_To_T_const_289_76f8d::<Object>(&raw mut hour) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let h = Object::NumberValue_Tagged_Object(hour.internal_op_deref_const_1a7e3());
    let mut m = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    let mut s = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    let mut milli = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut min = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, min).internal_To_T_const_289_76f8d::<Object>(&raw mut min) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        m = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            min.internal_op_deref_const_1a7e3(),
        ));
        if argc >= 3 {
            let mut sec = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
            let isolate_5 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, sec).internal_To_T_const_289_76f8d::<Object>(&raw mut sec)
            {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                );
            }
            s = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
                sec.internal_op_deref_const_1a7e3(),
            ));
            if argc >= 4 {
                let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(4));
                let isolate_6 = isolate;
                if !Object::ToNumber_Object_DirectHandle(isolate, ms)
                    .internal_To_T_const_289_76f8d::<Object>(&raw mut ms)
                {
                    return Tagged_Object::new_TaggedImpl_1_usize(
                        ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
                    );
                }
                milli = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
                    ms.internal_op_deref_const_1a7e3(),
                ));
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
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(
                &raw const m,
                &mut (time_within_day / (60 * 1000) % 60),
            ),
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const s, &mut (time_within_day / 1000 % 60)),
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.31 Date.prototype.setUTCMilliseconds(ms)
    pub unsafe fn DatePrototypeSetUTCMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.31 Date.prototype.setUTCMilliseconds(ms)
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCMilliseconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCMilliseconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, ms).internal_To_T_const_289_76f8d::<Object>(&raw mut ms) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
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
    let h = time_within_day / (60 * 60 * 1000);
    let m = time_within_day / (60 * 1000) % 60;
    let s = time_within_day / 1000 % 60;
    time_val = MakeDate(
        day as f64,
        MakeTime(h as f64, m as f64, s as f64, Object::NumberValue_Tagged_Object(ms.internal_op_deref_const_1a7e3())),
    );
    SetDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.32 Date.prototype.setUTCMinutes ( min, sec, ms )
    pub unsafe fn DatePrototypeSetUTCMinutes(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.32 Date.prototype.setUTCMinutes ( min, sec, ms )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCMinutes(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCMinutes(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCMinutes".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut min = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, min).internal_To_T_const_289_76f8d::<Object>(&raw mut min) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut s = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    let mut milli = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut sec = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, sec).internal_To_T_const_289_76f8d::<Object>(&raw mut sec) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        s = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            sec.internal_op_deref_const_1a7e3(),
        ));
        if argc >= 3 {
            let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(3));
            let isolate_5 = isolate;
            if !Object::ToNumber_Object_DirectHandle(isolate, ms).internal_To_T_const_289_76f8d::<Object>(&raw mut ms) {
                return Tagged_Object::new_TaggedImpl_1_usize(
                    ReadOnlyRoots::new_Isolate_ptr(isolate_5).exception().base.base.base,
                );
            }
            milli = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
                ms.internal_op_deref_const_1a7e3(),
            ));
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
    let h = time_within_day / (60 * 60 * 1000);
    let m = Object::NumberValue_Tagged_Object(min.internal_op_deref_const_1a7e3());
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h as f64,
            m,
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const s, &mut (time_within_day / 1000 % 60)),
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.31 Date.prototype.setUTCMonth ( month, date )
    pub unsafe fn DatePrototypeSetUTCMonth(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.31 Date.prototype.setUTCMonth ( month, date )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCMonth(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCMonth(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCMonth".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let this_date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut month = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(this_date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, month).internal_To_T_const_289_76f8d::<Object>(&raw mut month) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut dt = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut date = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, date).internal_To_T_const_289_76f8d::<Object>(&raw mut date) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        dt = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            date.internal_op_deref_const_1a7e3(),
        ));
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
    let m = Object::NumberValue_Tagged_Object(month.internal_op_deref_const_1a7e3());
    time_val = MakeDate(
        MakeDay(year as f64, m, __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const dt, &raw mut day)),
        time_within_day as f64,
    );
    SetDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(this_date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.34 Date.prototype.setUTCSeconds ( sec, ms )
    pub unsafe fn DatePrototypeSetUTCSeconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // ES6 section 20.3.4.34 Date.prototype.setUTCSeconds ( sec, ms )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetUTCSeconds(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetUTCSeconds(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setUTCSeconds".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let argc = args.length().wrapping_sub(1);
    let mut sec = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let mut time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, sec).internal_To_T_const_289_76f8d::<Object>(&raw mut sec) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut milli = __Cr_optional_15d95::<f64>::__Cr_new_b53cd();
    if argc >= 2 {
        let mut ms = DirectHandle::<Object>::internal_new_T_674_f08ef(args.at::<Object>(2));
        let isolate_4 = isolate;
        if !Object::ToNumber_Object_DirectHandle(isolate, ms).internal_To_T_const_289_76f8d::<Object>(&raw mut ms) {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        milli = __Cr_optional_15d95::<f64>::__Cr_new_T_389_124fd(Object::NumberValue_Tagged_Object(
            ms.internal_op_deref_const_1a7e3(),
        ));
    }
    if isnan_f64(time_val) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).nan_value().base.base.base,
        );
    }
    let time_ms: isize = rt::f64_to_isize(time_val);
    let day = DateCache::DaysFromTime(time_ms);
    let time_within_day = DateCache::TimeInDay(time_ms, day);
    let h = time_within_day / (60 * 60 * 1000);
    let m = (time_within_day / (60 * 1000) % 60) as f64;
    let s = Object::NumberValue_Tagged_Object(sec.internal_op_deref_const_1a7e3());
    time_val = MakeDate(
        day as f64,
        MakeTime(
            h as f64,
            m,
            s,
            __Cr_optional_15d95::<f64>::value_or_i32_ref_const_557(&raw const milli, &mut (time_within_day % 1000)),
        ),
    );
    SetDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.35 Date.prototype.toDateString ( )
    pub unsafe fn DatePrototypeToDateString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.35 Date.prototype.toDateString ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToDateString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToDateString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toDateString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kLocalDate,
    );
    let _buffer = rt::guard(buffer);
    let mut result = Handle::<String_>::new();
    let isolate_3 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::new_T(
            SmallVector_i8_128::data(buffer),
            SmallVector_i8_128::size(buffer),
        ),
        allocation_type::kYoung,
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.36 Date.prototype.toISOString ( )
    pub unsafe fn DatePrototypeToISOString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.36 Date.prototype.toISOString ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToISOString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToISOString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toISOString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
    if isnan_f64(time_val) {
        let isolate_3 = isolate;
        return Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError(Isolate::factory(isolate_3), message_template::kInvalidTimeValue)
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    rt::local!(buffer, SmallVector_i8_128);
    ToDateString(buffer, time_val, Isolate::date_cache(isolate), to_date_string_mode::kISODateAndTime);
    let _buffer = rt::guard(buffer);
    let mut result = Handle::<String_>::new();
    let isolate_4 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::new_T(
            SmallVector_i8_128::data(buffer),
            SmallVector_i8_128::size(buffer),
        ),
        allocation_type::kYoung,
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.41 Date.prototype.toString ( )
    pub unsafe fn DatePrototypeToString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.41 Date.prototype.toString ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kLocalDateAndTime,
    );
    let _buffer = rt::guard(buffer);
    let mut result = Handle::<String_>::new();
    let isolate_3 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::new_T(
            SmallVector_i8_128::data(buffer),
            SmallVector_i8_128::size(buffer),
        ),
        allocation_type::kYoung,
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.42 Date.prototype.toTimeString ( )
    pub unsafe fn DatePrototypeToTimeString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.42 Date.prototype.toTimeString ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToTimeString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToTimeString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toTimeString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kLocalTime,
    );
    let _buffer = rt::guard(buffer);
    let mut result = Handle::<String_>::new();
    let isolate_3 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::new_T(
            SmallVector_i8_128::data(buffer),
            SmallVector_i8_128::size(buffer),
        ),
        allocation_type::kYoung,
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sup-date.prototype.tolocaledatestring
    pub unsafe fn DatePrototypeToLocaleDateString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-date.prototype.tolocaledatestring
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
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    // method_name
    // date
    // locales
    // options
    // required
    // defaults
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSDateTimeFormat::ToLocaleDateTime(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSDate>(date),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        js_date_time_format_required_option::kDate,
        js_date_time_format_defaults_option::kDate,
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sup-date.prototype.tolocalestring
    pub unsafe fn DatePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-date.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToLocaleString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToLocaleString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::CountUsage(isolate, crate::include::v8_isolate::Isolate::kDateToLocaleString);
    let method_name: *const i8 = c"Date.prototype.toLocaleString".as_ptr();
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    // method_name
    // date
    // locales
    // options
    // required
    // defaults
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSDateTimeFormat::ToLocaleDateTime(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSDate>(date),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        js_date_time_format_required_option::kAny,
        js_date_time_format_defaults_option::kAll,
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// https://tc39.es/ecma402/#sup-date.prototype.tolocaletimestring
    pub unsafe fn DatePrototypeToLocaleTimeString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/ecma402/#sup-date.prototype.tolocaletimestring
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
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        method_name,
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    // method_name
    // date
    // locales
    // options
    // required
    // defaults
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSDateTimeFormat::ToLocaleDateTime(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<JSDate>(date),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        js_date_time_format_required_option::kTime,
        js_date_time_format_defaults_option::kTime,
        method_name,
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.43 Date.prototype.toUTCString ( )
    pub unsafe fn DatePrototypeToUTCString(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.43 Date.prototype.toUTCString ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToUTCString(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToUTCString(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toUTCString".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    rt::local!(buffer, SmallVector_i8_128);
    ToDateString(
        buffer,
        JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()),
        Isolate::date_cache(isolate),
        to_date_string_mode::kUTCDateAndTime,
    );
    let _buffer = rt::guard(buffer);
    let mut result = Handle::<String_>::new();
    let isolate_3 = isolate;
    if !Factory::NewStringFromUtf8(
        Isolate::factory(isolate),
        basic_string_view::<i8, char_traits_i8>::new_T(
            SmallVector_i8_128::data(buffer),
            SmallVector_i8_128::size(buffer),
        ),
        allocation_type::kYoung,
    )
    .internal_To_T_const_80_722a3(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_a21ff().base.base)
}

impl CppBuiltin {
    /// ES6 section B.2.4.1 Date.prototype.getYear ( )
    pub unsafe fn DatePrototypeGetYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.4.1 Date.prototype.getYear ( )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeGetYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeGetYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.getYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let time_val = JSDate::value(date.internal_op_arrow_const_e867b().op_arrow());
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
    /// ES6 section B.2.4.2 Date.prototype.setYear ( year )
    pub unsafe fn DatePrototypeSetYear(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section B.2.4.2 Date.prototype.setYear ( year )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeSetYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeSetYear(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.setYear".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    let mut year = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1));
    let isolate_3 = isolate;
    if !Object::ToNumber_Object_DirectHandle(isolate, year).internal_To_T_const_289_76f8d::<Object>(&raw mut year) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    let mut month_double: f64 = 0.0;
    let mut day_double: f64 = 1.0;
    let mut year_double = Object::NumberValue_Tagged_Object(year.internal_op_deref_const_1a7e3());
    if !isnan_f64(year_double) {
        let mut year_int = DoubleToInteger(year_double);
        if 0.0 <= year_int && year_int <= 99.0 {
            year_double = 1900.0 + year_int;
        }
    }
    let mut time_within_day: i32 = 0;
    if !isnan_f64(JSDate::value(date.internal_op_arrow_const_e867b().op_arrow())) {
        let time_ms: isize = rt::f64_to_isize(JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()));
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
    SetLocalDateValue(isolate, DirectHandle::<JSDate>::internal_new_T_674_f08ef(date), time_val)
}

impl CppBuiltin {
    /// ES6 section 20.3.4.37 Date.prototype.toJSON ( key )
    pub unsafe fn DatePrototypeToJson(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // ES6 section 20.3.4.37 Date.prototype.toJSON ( key )
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToJson(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToJson(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    let receiver = DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 0));
    let mut receiver_obj = DirectHandle::<JSReceiver>::new();
    let isolate_2 = isolate;
    if !Object::ToObject_Object_DirectHandle(isolate, receiver, std::ptr::null::<i8>())
        .internal_To_T_const_289_0bbc7(&raw mut receiver_obj)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    let mut primitive = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !Object::ToPrimitive_JSReceiver_DirectHandle(isolate, receiver_obj, to_primitive_hint::kNumber)
        .internal_To_T_const_289_0bbc7(&raw mut primitive)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    if IsNumber(primitive.internal_op_deref_const_1a7e3())
        && !isfinite_f64(Object::NumberValue_Tagged_Object(primitive.internal_op_deref_const_1a7e3()))
    {
        Tagged_Object::new_TaggedImpl_1_usize(ReadOnlyRoots::new_Isolate_ptr(isolate).null_value().base.base.base)
    } else {
        let name = DirectHandle::<String_>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                c"toISOString".as_ptr(),
                allocation_type::kYoung,
            ),
        );
        let mut function = DirectHandle::<Object>::new();
        let isolate_4 = isolate;
        if !Object::GetProperty_Isolate_ptr(
            isolate,
            DirectHandle::<JSAny>::new_T_669::<JSReceiver>(receiver_obj),
            DirectHandle::<Name>::new_T_669::<String_>(name),
        )
        .internal_To_T_const_85_50569(&raw mut function)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
            );
        }
        if !IsCallable(function.internal_op_deref_const_1a7e3()) {
            let isolate_5 = isolate;
            return Isolate::Throw(
                isolate_5,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewTypeError_MessageTemplate_T_1094_aa12d::<String_>(
                        Isolate::factory(isolate_5),
                        message_template::kCalledNonCallable,
                        name,
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
        }
        let mut result = Handle::<Object>::new();
        let isolate_6 = isolate;
        if !Execution::Call(
            isolate,
            function,
            DirectHandle::<Object>::new_T_669::<JSReceiver>(receiver_obj),
            base_Vector_d161b::<DirectHandle<Object>>::new(),
        )
        .internal_To_T_const_80_722a3(&raw mut result)
        {
            return Tagged_Object::new_TaggedImpl_1_usize(
                ReadOnlyRoots::new_Isolate_ptr(isolate_6).exception().base.base.base,
            );
        }
        result.internal_op_deref_const_2e33d()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_DatePrototypeToTemporalInstant(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_DatePrototypeToTemporalInstant(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Date.prototype.toTemporalInstant".as_ptr(),
                        allocation_type::kYoung,
                    ),
                    args.receiver(),
                )
                .internal_op_deref_const_a21ff()
                .base
                .base,
            ),
            std::ptr::null_mut::<MessageLocation>(),
            false,
        );
    }
    let date =
        internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSDate>(args.receiver(), SourceLocation::CurrentIfDebug());
    // 1. Let t be ? thisTimeValue(this value).
    let mut t = DirectHandle::<BigInt>::new();
    let isolate_3 = isolate;
    if !BigInt::FromNumber(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                JSDate::value(date.internal_op_arrow_const_e867b().op_arrow()),
            ),
        ),
    )
    .internal_To_T_const_85_50569(&raw mut t)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    // 2. Let ns be ? NumberToBigInt(t) × 10^6.
    let mut ns = DirectHandle::<BigInt>::new();
    let isolate_4 = isolate;
    if !BigInt::Multiply(
        isolate,
        t,
        DirectHandle::<BigInt>::internal_new_T_674_f08ef(BigInt::FromInt64_Isolate(
            isolate,
            1000000,
            allocation_type::kYoung,
        )),
    )
    .internal_To_T_const_85_50569(&raw mut ns)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_4).exception().base.base.base,
        );
    }
    // 3. Return ! CreateTemporalInstant(ns).
    Tagged_Object::new_TaggedImpl_1_usize(
        CreateTemporalInstantWithValidityCheck(isolate, ns).ToHandleChecked().internal_op_deref_const_6bcd5().base.base,
    )
}
