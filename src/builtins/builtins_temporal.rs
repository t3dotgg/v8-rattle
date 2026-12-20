// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-temporal.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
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
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandle_1ed7, DirectHandle_Number, HandleScope};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::internal_Cast_T_SourceLocation_520_d4b93;
use crate::src::objects::heap_object::{
    HeapObject, IsJSTemporalDuration, IsJSTemporalInstant, IsJSTemporalPlainDate, IsJSTemporalPlainDateTime,
    IsJSTemporalPlainMonthDay, IsJSTemporalPlainTime, IsJSTemporalPlainYearMonth, IsJSTemporalZonedDateTime,
};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::js_temporal_objects::{
    JSTemporalDuration, JSTemporalInstant, JSTemporalNowTimeZoneId, JSTemporalPlainDate, JSTemporalPlainDateTime,
    JSTemporalPlainMonthDay, JSTemporalPlainTime, JSTemporalPlainYearMonth, JSTemporalZonedDateTime,
};
use crate::src::objects::managed::CppGCManaged_Ptr;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Oddball;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::JSAny;
use crate::src::roots::roots::ReadOnlyRoots;

//
// Now
//

//
// Now
//

/// https://tc39.es/proposal-temporal/#sec-temporal.now.instant
pub unsafe fn Builtin_Impl_TemporalNowInstant(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    //
    // Now
    //

    // https://tc39.es/proposal-temporal/#sec-temporal.now.instant
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_2 = isolate;
    if !JSTemporalInstant::Now(isolate).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowInstant(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        //
        // Now
        //

        // https://tc39.es/proposal-temporal/#sec-temporal.now.instant
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalNowInstant(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
pub unsafe fn Builtin_Impl_TemporalNowTimeZoneId(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<String_>::new();
    let isolate_2 = isolate;
    if !JSTemporalNowTimeZoneId(isolate).internal_To_T_const_289_0bbc7(&raw mut result) {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowTimeZoneId(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.timezoneid
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalNowTimeZoneId(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
pub unsafe fn Builtin_Impl_TemporalNowPlainDateTimeISO(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainDateTime::NowISO(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowPlainDateTimeISO(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindatetimeiso
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalNowPlainDateTimeISO(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
pub unsafe fn Builtin_Impl_TemporalNowPlainDateISO(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainDate::NowISO(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowPlainDateISO(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.plaindateiso
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalNowPlainDateISO(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
pub unsafe fn Builtin_Impl_TemporalNowPlainTimeISO(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainTime::NowISO(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowPlainTimeISO(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.plaintimeiso
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalNowPlainTimeISO(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
pub unsafe fn Builtin_Impl_TemporalNowZonedDateTimeISO(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalZonedDateTime::NowISO(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalNowZonedDateTimeISO(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.now.zoneddatetimeiso
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalNowZonedDateTimeISO(args, isolate).base.ptr()
    }
}

//
// PlainDate
//

//
// PlainDate
//

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate
pub unsafe fn Builtin_Impl_TemporalPlainDateConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // calendar_like
    // iso_year
    // iso_month
    // iso_day
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainDate::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 4)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
pub unsafe fn Builtin_Impl_TemporalPlainDateFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainDate::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
pub unsafe fn Builtin_Impl_TemporalPlainDateCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainDate::Compare(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateCompare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.calendarid
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeCalendarId(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.calendarId".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Calendar::identifier(PlainDate::calendar(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust)));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeCalendarId(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.era
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeEra(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.era
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.era".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    PlainDate::era(&raw mut value, CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    if !string::__Cr_empty_const_672c8(&raw const value) {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::to_string_view(&raw const value),
                allocation_type::kYoung,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.era
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeEra(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.erayear
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeEraYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.eraYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = PlainDate::era_year(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.erayear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeEraYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.year
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.year
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.year".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::year(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value as isize)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.year
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.month
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.month
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.month".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::month(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.month
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthcode
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeMonthCode(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.monthCode".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    PlainDate::month_code(&raw mut value, CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_string_view(&raw const value),
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeMonthCode(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.day
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeDay(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.day".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::day(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.day
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeDay(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofweek
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeDayOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.dayOfWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::day_of_week(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeDayOfWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofyear
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeDayOfYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.dayOfYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::day_of_year(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDayOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.dayofyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeDayOfYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.weekofyear
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeWeekOfYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.weekofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.weekOfYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = PlainDate::week_of_year(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeWeekOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.weekofyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeWeekOfYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.yearofweek
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeYearOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.yearofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.YearOfWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = PlainDate::year_of_week(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeYearOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.yearofweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeYearOfWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinweek
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeDaysInWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.daysInWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::days_in_week(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDaysInWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeDaysInWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinmonth
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeDaysInMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.daysInMonth".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::days_in_month(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinmonth
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeDaysInMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinyear
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeDaysInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.daysInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::days_in_year(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.daysinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeDaysInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthsinyear
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeMonthsInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.monthsInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::months_in_year(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.monthsinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeMonthsInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.inleapyear
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeInLeapYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.inLeapYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDate::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDate::in_leap_year(CppGCManaged_Ptr::<PlainDate>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindate.prototype.inleapyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeInLeapYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeToPlainYearMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toPlainYearMonth".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::ToPlainYearMonth(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalPlainDatePrototypeToPlainYearMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainyearmonth
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeToPlainYearMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeToPlainMonthDay(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toPlainMonthDay".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::ToPlainMonthDay(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalPlainDatePrototypeToPlainMonthDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplainmonthday
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeToPlainMonthDay(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeAdd(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.add".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::Add(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDatePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.add
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeAdd(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.substract
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeSubtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.substract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.subtract".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::Subtract(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDatePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.substract
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeSubtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeWith(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.with".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::With(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDatePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.with
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeWith(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeWithCalendar(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.withCalendar".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::WithCalendar(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDatePrototypeWithCalendar(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.withcalendar
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeWithCalendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeUntil(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.until".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::Until(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDatePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.until
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeUntil(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeSince(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.since".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::Since(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDatePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.since
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeSince(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeEquals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.equals".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::Equals(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDatePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.equals
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeEquals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeToPlainDateTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toPlainDateTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::ToPlainDateTime(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDatePrototypeToPlainDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.toplaindatetime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeToPlainDateTime(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeToZonedDateTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toZonedDateTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::ToZonedDateTime(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDatePrototypeToZonedDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tozoneddatetime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeToZonedDateTime(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::ToString(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDatePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDatePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDate(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDate.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDate>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDate::ToJSON(isolate, DirectHandle::<JSTemporalPlainDate>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDatePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalPlainDatePrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindate.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainDate.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainDate.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDatePrototypeValueOf(args, isolate).base.ptr()
    }
}

//
// PlainTime
//

//
// PlainTime
//

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime
pub unsafe fn Builtin_Impl_TemporalPlainTimeConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // nanosecond
    // hour
    // minute
    // second
    // millisecond
    // microsecond
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainTime::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 4)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 5)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 6)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimeConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
pub unsafe fn Builtin_Impl_TemporalPlainTimeFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainTime::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimeFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimeFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
pub unsafe fn Builtin_Impl_TemporalPlainTimeCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainTime::Compare(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimeCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimeCompare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.hour
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeHour(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.hour
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.hour".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainTime::hour(CppGCManaged_Ptr::<PlainTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeHour(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.hour
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeHour(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.minute
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeMinute(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.minute
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.minute".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainTime::minute(CppGCManaged_Ptr::<PlainTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeMinute(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.minute
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeMinute(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.second
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeSecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.second
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.second".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainTime::second(CppGCManaged_Ptr::<PlainTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeSecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.second
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeSecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.millisecond
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeMillisecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.millisecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.millisecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainTime::millisecond(CppGCManaged_Ptr::<PlainTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeMillisecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.millisecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeMillisecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.microsecond
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeMicrosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.microsecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.microsecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainTime::microsecond(CppGCManaged_Ptr::<PlainTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeMicrosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.microsecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeMicrosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.nanosecond
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeNanosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.nanosecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.nanosecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainTime::nanosecond(CppGCManaged_Ptr::<PlainTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeNanosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaintime.prototype.nanosecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeNanosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeAdd(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.add".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::Add(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainTimePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.add
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeAdd(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeSubtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.subtract".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::Subtract(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainTimePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.subtract
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeSubtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeWith(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.with".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::With(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainTimePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.with
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeWith(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeUntil(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.until".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::Until(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainTimePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.until
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeUntil(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeSince(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.since".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::Since(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainTimePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.since
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeSince(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeRound(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.round".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::Round(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainTimePrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.round
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeRound(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeEquals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.equals".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::Equals(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainTimePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.equals
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeEquals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::ToString(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainTimePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainTimePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindtimeprototype.tojson
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindtimeprototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainTime.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainTime::ToJSON(isolate, DirectHandle::<JSTemporalPlainTime>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainTimePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindtimeprototype.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalPlainTimePrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaintime.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainTime.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainTime.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainTimePrototypeValueOf(args, isolate).base.ptr()
    }
}

//
// PlainDateTime
//

//
// PlainDateTime
//

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime
pub unsafe fn Builtin_Impl_TemporalPlainDateTimeConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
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
    let isolate_2 = isolate;
    if !JSTemporalPlainDateTime::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 4)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 5)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 6)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 7)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 8)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 9)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 10)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimeConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
pub unsafe fn Builtin_Impl_TemporalPlainDateTimeFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainDateTime::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimeFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimeFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
pub unsafe fn Builtin_Impl_TemporalPlainDateTimeCompare(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainDateTime::Compare(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimeCompare(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimeCompare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.calendarid
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeCalendarId(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.calendarId".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value =
        Calendar::identifier(PlainDateTime::calendar(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust)));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeCalendarId(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.year".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::year(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value as isize)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeEra(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.era".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    PlainDateTime::era(&raw mut value, CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    if !string::__Cr_empty_const_672c8(&raw const value) {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::to_string_view(&raw const value),
                allocation_type::kYoung,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeEra(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.erayear
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeEraYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.eraYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = PlainDateTime::era_year(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.erayear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeEraYear(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.month".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::month(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthcode
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeMonthCode(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.monthCode".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    PlainDateTime::month_code(&raw mut value, CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_string_view(&raw const value),
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeMonthCode(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.day
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeDay(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.day".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::day(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.day
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeDay(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.hour
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeHour(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.hour
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.hour".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::hour(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeHour(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.hour
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeHour(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.minute
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeMinute(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.minute
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.minute".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::minute(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMinute(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.minute
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeMinute(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.second
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeSecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.second
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.second".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::second(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeSecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.second
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeSecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.millisecond
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeMillisecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.millisecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.millisecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::millisecond(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMillisecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.millisecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeMillisecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.microsecond
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeMicrosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.microsecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.microsecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::microsecond(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMicrosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.microsecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeMicrosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.nanosecond
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeNanosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.nanosecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.nanosecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::nanosecond(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeNanosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.nanosecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeNanosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofweek
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeDayOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.dayOfWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::day_of_week(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeDayOfWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofyear
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeDayOfYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.dayOfYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::day_of_year(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDayOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.dayofyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeDayOfYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.weekofyear
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeWeekOfYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.weekofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.weekOfYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = PlainDateTime::week_of_year(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeWeekOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.weekofyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeWeekOfYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.yearofweek
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeYearOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.yearofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.YearOfWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = PlainDateTime::year_of_week(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeYearOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.yearofweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeYearOfWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinweek
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeDaysInWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.daysInWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::days_in_week(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDaysInWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeDaysInWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinmonth
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeDaysInMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.daysInMonth".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::days_in_month(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinmonth
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeDaysInMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinyear
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeDaysInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.daysInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::days_in_year(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.daysinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeDaysInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthsinyear
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeMonthsInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.monthsInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::months_in_year(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.monthsinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeMonthsInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.inleapyear
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeInLeapYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.inLeapYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainDateTime::in_leap_year(CppGCManaged_Ptr::<PlainDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plaindatetime.prototype.inleapyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeInLeapYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeWith(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.with".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::With(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.with
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeWith(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplainTime
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeWithPlainTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplainTime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.withPlainTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::WithPlainTime(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeWithPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withplainTime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeWithPlainTime(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeWithCalendar(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.withCalendar".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::WithCalendar(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeWithCalendar(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.withcalendar
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeWithCalendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeAdd(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.add".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::Add(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.add
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeAdd(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeSubtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.subtract".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::Subtract(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.subtract
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeSubtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeUntil(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.until".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::Until(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.until
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeUntil(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeSince(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.since".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::Since(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.since
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeSince(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeRound(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.round".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::Round(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.round
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeRound(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeEquals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.equals".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::Equals(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.equals
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeEquals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::ToString(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainddatetimeprototype.tojson
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainddatetimeprototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::ToJSON(isolate, DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainDateTimePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainddatetimeprototype.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainDateTime.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainDateTime.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeValueOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeToZonedDateTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toZonedDateTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::ToZonedDateTime(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainDateTimePrototypeToZonedDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.tozoneddatetime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeToZonedDateTime(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeToPlainDate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toPlainDate".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::ToPlainDate(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalPlainDateTimePrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaindate
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeToPlainDate(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
pub unsafe fn Builtin_Impl_TemporalPlainDateTimePrototypeToPlainTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainDateTime.prototype.toPlainTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainDateTime::ToPlainTime(
        isolate,
        DirectHandle::<JSTemporalPlainDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalPlainDateTimePrototypeToPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plaindatetime.prototype.toplaintime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainDateTimePrototypeToPlainTime(args, isolate).base.ptr()
    }
}

//
// PlainYearMonth
//

//
// PlainYearMonth
//

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // reference_iso_day
    // iso_year
    // iso_month
    // calendar_like
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainYearMonth::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 4)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainYearMonth::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthFrom(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthCompare(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainYearMonth::Compare(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthCompare(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthCompare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.calendarid
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeCalendarId(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.calendarId".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value =
        Calendar::identifier(PlainYearMonth::calendar(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust)));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeCalendarId(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.year
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.year
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.year".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainYearMonth::year(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value as isize)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.year
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.era
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeEra(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.era
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.era".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    PlainYearMonth::era(&raw mut value, CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    if !string::__Cr_empty_const_672c8(&raw const value) {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::to_string_view(&raw const value),
                allocation_type::kYoung,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.era
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeEra(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.erayear
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeEraYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.eraYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = PlainYearMonth::era_year(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.erayear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeEraYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.month
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.month
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.month".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainYearMonth::month(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.month
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthcode
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeMonthCode(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.monthCode".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    PlainYearMonth::month_code(&raw mut value, CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_string_view(&raw const value),
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeMonthCode(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinmonth
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeDaysInMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.daysInMonth".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainYearMonth::days_in_month(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinmonth
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeDaysInMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinyear
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeDaysInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.daysInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainYearMonth::days_in_year(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.daysinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeDaysInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthsinyear
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeMonthsInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.monthsInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainYearMonth::months_in_year(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.monthsinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeMonthsInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.inleapyear
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeInLeapYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.inLeapYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainYearMonth::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainYearMonth::in_leap_year(CppGCManaged_Ptr::<PlainYearMonth>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainYearMonthPrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainyearmonth.prototype.inleapyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeInLeapYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeWith(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.with".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::With(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.with
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeWith(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeAdd(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.add".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::Add(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.add
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeAdd(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeSubtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.subtract".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainYearMonth>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::Subtract(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.subtract
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeSubtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeUntil(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.until".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::Until(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.until
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeUntil(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeSince(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.since".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::Since(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.since
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeSince(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeEquals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.equals".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::Equals(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.equals
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeEquals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tostring
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::ToString(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tojson
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::ToJSON(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainYearMonth.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainYearMonth.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeValueOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
pub unsafe fn Builtin_Impl_TemporalPlainYearMonthPrototypeToPlainDate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainYearMonth(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainYearMonth.prototype.toPlainDate".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainYearMonth>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainYearMonth::ToPlainDate(
        isolate,
        DirectHandle::<JSTemporalPlainYearMonth>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainYearMonthPrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainyearmonth.prototype.toplaindate
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainYearMonthPrototypeToPlainDate(args, isolate).base.ptr()
    }
}

//
// PlainMonthDay
//

//
// PlainMonthDay
//

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // reference_iso_year
    // iso_month
    // iso_day
    // calendar_like
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainMonthDay::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 4)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    let isolate_2 = isolate;
    if !JSTemporalPlainMonthDay::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.calendarid
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeCalendarId(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.calendarId".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainMonthDay::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value =
        Calendar::identifier(PlainMonthDay::calendar(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(&raw mut rust)));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeCalendarId(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.day
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeDay(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.day".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainMonthDay::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = PlainMonthDay::day(CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.day
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeDay(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.monthcode
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeMonthCode(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.plainmonthday.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.monthCode".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalPlainMonthDay::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    PlainMonthDay::month_code(&raw mut value, CppGCManaged_Ptr::<PlainMonthDay>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_string_view(&raw const value),
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeMonthCode(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeWith(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.with".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainMonthDay>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainMonthDay::With(
        isolate,
        DirectHandle::<JSTemporalPlainMonthDay>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainMonthDayPrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.with
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeWith(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeEquals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.equals".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainMonthDay::Equals(
        isolate,
        DirectHandle::<JSTemporalPlainMonthDay>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainMonthDayPrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.equals
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeEquals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainMonthDay::ToString(
        isolate,
        DirectHandle::<JSTemporalPlainMonthDay>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainMonthDayPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.tojson
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainMonthDay::ToJSON(isolate, DirectHandle::<JSTemporalPlainMonthDay>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalPlainMonthDayPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainMonthDay::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalPlainMonthDay>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalPlainMonthDayPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.PlainMonthDay.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.PlainMonthDay.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeValueOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
pub unsafe fn Builtin_Impl_TemporalPlainMonthDayPrototypeToPlainDate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalPlainMonthDay(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.PlainMonthDay.prototype.toPlainDate".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalPlainMonthDay>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalPlainMonthDay::ToPlainDate(
        isolate,
        DirectHandle::<JSTemporalPlainMonthDay>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalPlainMonthDayPrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.plainmonthday.prototype.toplaindate
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalPlainMonthDayPrototypeToPlainDate(args, isolate).base.ptr()
    }
}

//
// ZonedDateTime
//

//
// ZonedDateTime
//

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime
pub unsafe fn Builtin_Impl_TemporalZonedDateTimeConstructor(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    // calendar_like
    // epoch_nanoseconds
    // time_zone_like
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalZonedDateTime::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimeConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
pub unsafe fn Builtin_Impl_TemporalZonedDateTimeFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_2 = isolate;
    if !JSTemporalZonedDateTime::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimeFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimeFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
pub unsafe fn Builtin_Impl_TemporalZonedDateTimeCompare(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    let isolate_2 = isolate;
    if !JSTemporalZonedDateTime::Compare(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimeCompare(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimeCompare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.calendarid
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeCalendarId(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.calendarid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.calendarId".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value =
        Calendar::identifier(ZonedDateTime::calendar(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust)));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeCalendarId(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeTimeZoneId(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.time_zone".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::TimeZoneId(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalZonedDateTimePrototypeTimeZoneId(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.timezoneid
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeTimeZoneId(args, isolate).base.ptr()
    }
}

pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.year".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::year(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value as isize)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.era
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeEra(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.era
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.era".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    ZonedDateTime::era(&raw mut value, CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    if !string::__Cr_empty_const_672c8(&raw const value) {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                string::to_string_view(&raw const value),
                allocation_type::kYoung,
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEra(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.era
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeEra(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.erayear
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeEraYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.erayear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.eraYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = ZonedDateTime::era_year(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEraYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.erayear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeEraYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.month
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.month
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.month".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::month(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.month
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthcode
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeMonthCode(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthcode
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.monthCode".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = rt::room!(string);
    ZonedDateTime::month_code(&raw mut value, CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    let _value = rt::guard(&raw mut value);
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_string_view_AllocationType_96212(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            string::to_string_view(&raw const value),
            allocation_type::kYoung,
        )
        .internal_op_deref_const_a21ff()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeMonthCode(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.day
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeDay(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.day
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.day".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::day(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.day
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeDay(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hour
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeHour(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hour
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.hour".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::hour(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeHour(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hour
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeHour(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.minute
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeMinute(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.minute
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.minute".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::minute(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMinute(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.minute
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeMinute(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.second
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeSecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.second
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.second".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::second(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeSecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.second
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeSecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.millisecond
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeMillisecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.millisecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.millisecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::millisecond(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMillisecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.millisecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeMillisecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.microsecond
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeMicrosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.microsecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.microsecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::microsecond(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMicrosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.microsecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeMicrosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.nanosecond
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeNanosecond(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.nanosecond
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.nanosecond".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::nanosecond(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeNanosecond(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.nanosecond
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeNanosecond(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochmilliseconds
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeEpochMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochmilliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.epochMilliseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::epoch_milliseconds(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value as f64)
        .internal_op_deref_const_fd519()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeEpochMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochmilliseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeEpochMilliseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeEpochNanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.nanoseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<BigInt>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::EpochNanoseconds(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalZonedDateTimePrototypeEpochNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.epochnanoseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeEpochNanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofweek
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeDayOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.dayOfWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::day_of_week(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDayOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeDayOfWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofyear
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeDayOfYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.dayOfYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::day_of_year(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDayOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.dayofyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeDayOfYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.weekofyear
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeWeekOfYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.weekofyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.weekOfYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = ZonedDateTime::week_of_year(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<u8>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeWeekOfYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.weekofyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeWeekOfYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.yearofweek
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeYearOfWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.yearofweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.YearOfWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let mut value = ZonedDateTime::year_of_week(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    if value.base.base.base.base.base.__Cr_has_value_const_bef97() {
        FactoryBase::<Factory>::NewNumber::<0>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            *__Cr_optional_15d95::<i32>::__Cr_value_f7c19(&raw mut value) as f64,
        )
        .internal_op_deref_const_fd519()
        .base
    } else {
        Tagged_Object::new_TaggedImpl_1_usize(
            FactoryBase::<Factory>::internal_undefined_value_cd139(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        )
    }
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeYearOfWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.yearofweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeYearOfWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeHoursInDay(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.hoursInDay".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle_Number::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::HoursInDay(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_8c205().base
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeHoursInDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.hoursinday
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeHoursInDay(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinweek
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeDaysInWeek(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinweek
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.daysInWeek".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::days_in_week(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDaysInWeek(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinweek
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeDaysInWeek(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinmonth
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeDaysInMonth(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinmonth
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.daysInMonth".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::days_in_month(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDaysInMonth(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinmonth
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeDaysInMonth(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinyear
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeDaysInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.daysInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::days_in_year(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeDaysInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.daysinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeDaysInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthsinyear
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeMonthsInYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthsinyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.monthsInYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::months_in_year(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(value as i32).base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeMonthsInYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.monthsinyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeMonthsInYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.inleapyear
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeInLeapYear(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.inleapyear
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.inLeapYear".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalZonedDateTime::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = ZonedDateTime::in_leap_year(CppGCManaged_Ptr::<ZonedDateTime>::op_arrow(&raw mut rust));
    Tagged_Object::new_TaggedImpl_1_usize(
        FactoryBase::<Factory>::internal_ToBoolean_bool_3796a(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            value,
        )
        .internal_op_deref_const_a21ff()
        .base
        .base,
    )
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeInLeapYear(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.inleapyear
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeInLeapYear(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeOffsetNanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.offsetNanoseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Object>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::OffsetNanoseconds(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_1a7e3()
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeOffsetNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offsetnanoseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeOffsetNanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeOffset(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.offset".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::Offset(isolate, DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeOffset(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.zoneddatetime.prototype.offset
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeOffset(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeWith(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.with".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::With(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.with
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeWith(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeWithPlainTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.withPlainTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::WithPlainTime(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeWithPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withplaintime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeWithPlainTime(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeWithTimeZone(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.withTimeZone".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::WithTimeZone(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeWithTimeZone(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withtimezone
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeWithTimeZone(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeWithCalendar(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.withCalendar".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::WithCalendar(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeWithCalendar(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.withcalendar
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeWithCalendar(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeAdd(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.add".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::Add(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.add
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeAdd(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeSubtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.subtract".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::Subtract(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.subtract
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeSubtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeSince(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.since".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::Since(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.since
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeSince(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeUntil(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.until".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::Until(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.until
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeUntil(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeRound(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.round".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::Round(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.round
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeRound(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeEquals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.equals".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::Equals(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.equals
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeEquals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::ToString(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalZonedDateTimePrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zonedddatetimeprototype.tojson
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zonedddatetimeprototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::ToJSON(isolate, DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zonedddatetimeprototype.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.ZonedDateTime.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.ZonedDateTime.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeValueOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeStartOfDay(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.startOfDay".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::StartOfDay(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalZonedDateTimePrototypeStartOfDay(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.startofday
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeStartOfDay(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeGetTimeZoneTransition(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.getTimeZoneTransition".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle_1ed7::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::GetTimeZoneTransition(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_5a375().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalZonedDateTimePrototypeGetTimeZoneTransition(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.gettimezonetransition
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeGetTimeZoneTransition(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeToInstant(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toInstant".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::ToInstant(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalZonedDateTimePrototypeToInstant(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toinstant
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeToInstant(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeToPlainDate(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toPlainDate".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDate>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::ToPlainDate(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalZonedDateTimePrototypeToPlainDate(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindate
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeToPlainDate(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeToPlainTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toPlainTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::ToPlainTime(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalZonedDateTimePrototypeToPlainTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaintime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeToPlainTime(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
pub unsafe fn Builtin_Impl_TemporalZonedDateTimePrototypeToPlainDateTime(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalZonedDateTime(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.ZonedDateTime.prototype.toPlainDateTime".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalZonedDateTime>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalPlainDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalZonedDateTime::ToPlainDateTime(
        isolate,
        DirectHandle::<JSTemporalZonedDateTime>::internal_new_T_674_f08ef(obj),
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
    pub unsafe fn TemporalZonedDateTimePrototypeToPlainDateTime(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.zoneddatetime.prototype.toplaindatetime
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalZonedDateTimePrototypeToPlainDateTime(args, isolate).base.ptr()
    }
}

//
// Duration
//

//
// Duration
//

/// https://tc39.es/proposal-temporal/#sec-temporal.duration
pub unsafe fn Builtin_Impl_TemporalDurationConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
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
    let isolate_2 = isolate;
    if !JSTemporalDuration::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 4)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 5)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 6)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 7)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 8)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 9)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 10)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.from
pub unsafe fn Builtin_Impl_TemporalDurationFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_2 = isolate;
    if !JSTemporalDuration::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
pub unsafe fn Builtin_Impl_TemporalDurationCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    let isolate_2 = isolate;
    if !JSTemporalDuration::Compare(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 3)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationCompare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.years
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeYears(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.years
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.years".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::years(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeYears(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.years
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeYears(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.months
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeMonths(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.months
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.months".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::months(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeMonths(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.months
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeMonths(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.weeks
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeWeeks(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.weeks
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.weeks".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::weeks(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeWeeks(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.weeks
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeWeeks(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.days
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeDays(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.days
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.days".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::days(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeDays(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.days
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeDays(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.hours
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeHours(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.hours
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.hours".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::hours(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeHours(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.hours
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeHours(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.minutes
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeMinutes(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.minutes
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.minutes".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::minutes(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeMinutes(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.minutes
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeMinutes(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.seconds
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeSeconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.seconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.seconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::seconds(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeSeconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.seconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeSeconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.milliseconds
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.milliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.milliseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::milliseconds(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumberFromInt64_0(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_8c205()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.milliseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeMilliseconds(args, isolate).base.ptr()
    }
}

/// In theory the Duration may have millisecond values that are out of range for
/// a float (but in range for a BigInt). Spec asks these functions to be
/// converted to a Number so we can just produce Infinity when we are out of
/// range.
/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.microseconds
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeMicroseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // In theory the Duration may have millisecond values that are out of range for
    // a float (but in range for a BigInt). Spec asks these functions to be
    // converted to a Number so we can just produce Infinity when we are out of
    // range.
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.microseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.microseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::microseconds(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_fd519()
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeMicroseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.nanoseconds
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeNanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.nanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.nanoseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut rust = JSTemporalDuration::wrapped_rust(obj.internal_op_arrow_const_e867b().op_arrow());
    let _rust = rt::guard(&raw mut rust);
    let value = Duration::nanoseconds(CppGCManaged_Ptr::<Duration>::op_arrow(&raw mut rust));
    FactoryBase::<Factory>::NewNumber::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, value)
        .internal_op_deref_const_fd519()
        .base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.nanoseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeNanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeSign(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.sign".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Smi>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Sign(isolate, DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeSign(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.sign
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeSign(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeBlank(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.blank".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Blank(isolate, DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeBlank(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.duration.prototype.blank
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeBlank(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeWith(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.with".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::With(
        isolate,
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalDurationPrototypeWith(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.with
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeWith(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeNegated(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.negated".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Negated(isolate, DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeNegated(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.negated
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeNegated(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeAbs(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.abs".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Abs(isolate, DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeAbs(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.abs
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeAbs(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeAdd(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.add".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Add(
        isolate,
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalDurationPrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.add
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeAdd(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeSubtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.subtract".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Subtract(
        isolate,
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalDurationPrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.subtract
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeSubtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeRound(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.round".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Round(
        isolate,
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalDurationPrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.round
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeRound(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeTotal(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.total".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle_Number::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::Total(
        isolate,
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_8c205().base
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeTotal(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.total
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeTotal(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::ToString(
        isolate,
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalDurationPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.tojson
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::ToJSON(isolate, DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalDurationPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalDuration(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Duration.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalDuration>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalDuration::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalDuration>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalDurationPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalDurationPrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.duration.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.Duration.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.Duration.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalDurationPrototypeValueOf(args, isolate).base.ptr()
    }
}

/// Instant
/// https://tc39.es/proposal-temporal/#sec-temporal.instant
pub unsafe fn Builtin_Impl_TemporalInstantConstructor(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // Instant
    // https://tc39.es/proposal-temporal/#sec-temporal.instant
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_2 = isolate;
    if !JSTemporalInstant::Constructor(
        isolate,
        DirectHandle::<JSFunction>::internal_new_T_674_f08ef(args.target()),
        DirectHandle::<HeapObject>::internal_new_T_674_f08ef(args.new_target()),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantConstructor(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // Instant
        // https://tc39.es/proposal-temporal/#sec-temporal.instant
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantConstructor(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.from
pub unsafe fn Builtin_Impl_TemporalInstantFrom(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.from
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_2 = isolate;
    if !JSTemporalInstant::From(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantFrom(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.from
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantFrom(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
pub unsafe fn Builtin_Impl_TemporalInstantFromEpochMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_2 = isolate;
    if !JSTemporalInstant::FromEpochMilliseconds(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantFromEpochMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochmilliseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantFromEpochMilliseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
pub unsafe fn Builtin_Impl_TemporalInstantFromEpochNanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_2 = isolate;
    if !JSTemporalInstant::FromEpochNanoseconds(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantFromEpochNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.fromepochnanoseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantFromEpochNanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
pub unsafe fn Builtin_Impl_TemporalInstantCompare(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut result = DirectHandle::<Smi>::new();
    let isolate_2 = isolate;
    if !JSTemporalInstant::Compare(
        isolate,
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
    )
    .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_2).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_d0b72().base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantCompare(args_length: i32, args_object: *mut usize, isolate: *mut Isolate) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.compare
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantCompare(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochnanoseconds
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeEpochNanoseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochnanoseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.epochNanoseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<BigInt>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::EpochNanoseconds(isolate, DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeEpochNanoseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochnanoseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeEpochNanoseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochmilliseconds
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeEpochMilliseconds(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochmilliseconds
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.epochMilliseconds".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle_Number::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::EpochMilliseconds(isolate, DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    result.internal_op_deref_const_8c205().base
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeEpochMilliseconds(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-get-temporal.instant.prototype.epochmilliseconds
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeEpochMilliseconds(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeAdd(args: BuiltinArguments, isolate: *mut Isolate) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.add".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::Add(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalInstantPrototypeAdd(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.add
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeAdd(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeSubtract(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.subtract".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::Subtract(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalInstantPrototypeSubtract(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.subtract
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeSubtract(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeUntil(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.until".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::Until(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalInstantPrototypeUntil(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.until
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeUntil(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeSince(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.since".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalDuration>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::Since(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalInstantPrototypeSince(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.since
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeSince(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeRound(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.round".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalInstant>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::Round(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalInstantPrototypeRound(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.round
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeRound(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeEquals(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.equals".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<Oddball>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::Equals(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalInstantPrototypeEquals(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.equals
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeEquals(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeToString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::ToString(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalInstantPrototypeToString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tostring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeToString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeToLocaleString(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toLocaleString".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::ToLocaleString(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 2)),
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
    pub unsafe fn TemporalInstantPrototypeToLocaleString(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tolocalestring
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeToLocaleString(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeToJSON(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toJSON".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<String_>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::ToJSON(isolate, DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj))
        .internal_To_T_const_289_0bbc7(&raw mut result)
    {
        return Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate_3).exception().base.base.base,
        );
    }
    Tagged_Object::new_TaggedImpl_1_usize(result.internal_op_deref_const_6bcd5().base.base)
}

impl CppBuiltin {
    pub unsafe fn TemporalInstantPrototypeToJSON(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tojson
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeToJSON(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.valueof
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeValueOf(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.valueof
    let _scope = rt::scoped(HandleScope::new(isolate));
    let isolate_2 = isolate;
    Isolate::Throw(
        isolate_2,
        Tagged_Object::new_TaggedImpl_1_usize(
            Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, String_>(
                Isolate::factory(isolate_2),
                message_template::kDoNotUse,
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"Temporal.Instant.prototype.valueOf".as_ptr(),
                    allocation_type::kYoung,
                ),
                FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    c"use Temporal.Instant.prototype.compare for comparison.".as_ptr(),
                    allocation_type::kYoung,
                ),
            )
            .internal_op_deref_const_a21ff()
            .base
            .base,
        ),
        std::ptr::null_mut::<MessageLocation>(),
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
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeValueOf(args, isolate).base.ptr()
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
pub unsafe fn Builtin_Impl_TemporalInstantPrototypeToZonedDateTimeISO(
    args: BuiltinArguments,
    isolate: *mut Isolate,
) -> Tagged_Object {
    // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
    let _scope = rt::scoped(HandleScope::new(isolate));
    if !IsJSTemporalInstant(args.receiver().internal_op_deref_const_fd519().base) {
        let isolate_2 = isolate;
        return Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_T_1094_dbab7::<String_, JSAny>(
                    Isolate::factory(isolate_2),
                    message_template::kIncompatibleMethodReceiver,
                    FactoryBase::<Factory>::internal_NewStringFromAsciiChecked_i8_ptr_AllocationType_b3956(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        c"Temporal.Instant.prototype.toZonedDateTimeISO".as_ptr(),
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
    let obj = internal_Cast_T_SourceLocation_520_d4b93::<JSAny, JSTemporalInstant>(
        args.receiver(),
        SourceLocation::CurrentIfDebug(),
    );
    let mut result = DirectHandle::<JSTemporalZonedDateTime>::new();
    let isolate_3 = isolate;
    if !JSTemporalInstant::ToZonedDateTimeISO(
        isolate,
        DirectHandle::<JSTemporalInstant>::internal_new_T_674_f08ef(obj),
        DirectHandle::<Object>::internal_new_T_674_f08ef(args.atOrUndefined(isolate, 1)),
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
    pub unsafe fn TemporalInstantPrototypeToZonedDateTimeISO(
        args_length: i32,
        args_object: *mut usize,
        isolate: *mut Isolate,
    ) -> usize {
        // https://tc39.es/proposal-temporal/#sec-temporal.instant.prototype.tozoneddatetimeiso
        let args = BuiltinArguments::new(args_length, args_object);
        Builtin_Impl_TemporalInstantPrototypeToZonedDateTimeISO(args, isolate).base.ptr()
    }
}
