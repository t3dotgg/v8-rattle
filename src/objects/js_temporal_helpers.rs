// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-helpers.cc, src/objects/js-temporal-helpers.h

use crate::include::v8_maybe::{
    Just_DurationRecord, Just_TimeDurationRecord, Just_bool, Just_f64_148, Maybe_DurationRecord,
    Maybe_TimeDurationRecord, Maybe_bool, Maybe_f64, kNullMaybe,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::traits::isfinite_f64;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__utility::pair::pair_DirectHandle_String__f64_ptr;
use crate::src::copies::lib::array::array_70b4;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSReceiver, DirectHandle_Name, DirectHandle_Number, DirectHandle_Object, DirectHandle_String_,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{Cast_JSReceiver_Object_DirectHandle, Cast_Number_Object_Tagged};
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsNaN, Object};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::tagged::Tagged_Object;

// https://tc39.es/proposal-temporal/#sec-isintegralnumber
pub unsafe fn IsIntegralNumber(isolate: *mut Isolate, argument: DirectHandle_Object) -> bool {
    // 1. If Type(argument) is not Number, return false.
    if !IsNumber(argument.op_deref()) {
        return false;
    }
    // 2. If argument is NaN, +∞𝔽, or -∞𝔽, return false.
    let number = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
        argument.op_deref(),
        SourceLocation::CurrentIfDebug(),
    ));
    if !isfinite_f64(number) {
        return false;
    }
    // 3. If floor(abs(ℝ(argument))) ≠ abs(ℝ(argument)), return false.
    if rt::math::floor(abs_f64(number)) != abs_f64(number) {
        return false;
    }
    // 4. Return true.
    true
}

// https://tc39.es/proposal-temporal/#sec-temporal-tointegerwithoutrounding
pub unsafe fn ToIntegerWithoutRounding(isolate: *mut Isolate, argument: DirectHandle_Object) -> Maybe_f64 {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, argument).To_Number(&raw mut number) {
        return Maybe_f64::new_NullMaybeType(kNullMaybe);
    }
    // 2. If number is NaN, +0𝔽, or −0𝔽 return 0.
    if IsNaN(number.op_deref().base) || Object::NumberValue_Tagged_Number(number.op_deref()) == 0.0 {
        return Just_f64_148(0.0);
    }
    // 3. If IsIntegralNumber(number) is false, throw a RangeError exception.
    if !IsIntegralNumber(isolate, DirectHandle_Object::new_Number_DirectHandle_Number(number)) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewRangeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_21(
                        Isolate::factory(isolate),
                        c"Number not integral.".as_ptr() as *const [i8; 21],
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
    // 4. Return ℝ(number).
    Just_f64_148(Object::NumberValue_Tagged_Number(number.op_deref()))
}

// Helper function to loop through Table 8 Duration Record Fields
// This function implement
// "For each row of Table 8, except the header row, in table order, do"
// loop. It is designed to be used to implement the common part of
// ToPartialDuration, ToTemporalDurationRecord
pub unsafe fn IterateDurationRecordFieldsTable(
    isolate: *mut Isolate,
    temporal_duration_like: DirectHandle_JSReceiver,
    RowFunction: Option<unsafe fn(*mut Isolate, usize, usize, *mut f64) -> Maybe_bool>,
    record: *mut DurationRecord,
) -> Maybe_bool {
    let factory = Isolate::factory(isolate);
    let mut table8 = array_70b4 {
        __elems_: [
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::days_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).time_duration.days,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::hours_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).time_duration.hours,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::microseconds_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).time_duration.microseconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::milliseconds_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).time_duration.milliseconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::minutes_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).time_duration.minutes,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::months_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).months,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::nanoseconds_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).time_duration.nanoseconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::seconds_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).time_duration.seconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::weeks_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).weeks,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase_Factory::years_string(factory as *mut FactoryBase_Factory),
                &raw mut (*record).years,
            ),
        ],
    };
    // x. Let any be false.
    let mut any: bool = false;
    // x+1. For each row of Table 8, except the header row, in table order, do
    for row in rt::each(array_70b4::begin(&raw mut table8).__i_, array_70b4::end(&raw mut table8).__i_) {
        let mut result = false;
        if !Maybe_bool::To(
            &rt::known(RowFunction)(
                isolate,
                rt::same_bytes(temporal_duration_like),
                rt::same_bytes((*row).first),
                (*row).second,
            ),
            &raw mut result,
        ) {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        any |= result;
    }
    Just_bool(any)
}

// https://tc39.es/proposal-temporal/#sec-temporal-isvalidduration
pub unsafe fn IsValidDuration(isolate: *mut Isolate, dur: *const DurationRecord) -> bool {
    // 1. Let sign be ! DurationSign(years, months, weeks, days, hours, minutes,
    // seconds, milliseconds, microseconds, nanoseconds).
    let sign = DurationRecord::Sign(dur);
    // 2. For each value v of « years, months, weeks, days, hours, minutes,
    // seconds, milliseconds, microseconds, nanoseconds », do a. If v is not
    // finite, return false. b. If v < 0 and sign > 0, return false. c. If v > 0
    // and sign < 0, return false.
    // 3. Return true.
    let time: *const TimeDurationRecord = &raw const (*dur).time_duration;
    if !(isfinite_f64((*dur).years)
        && isfinite_f64((*dur).months)
        && isfinite_f64((*dur).weeks)
        && isfinite_f64((*time).days)
        && isfinite_f64((*time).hours)
        && isfinite_f64((*time).minutes)
        && isfinite_f64((*time).seconds)
        && isfinite_f64((*time).milliseconds)
        && isfinite_f64((*time).microseconds)
        && isfinite_f64((*time).nanoseconds))
    {
        return false;
    }
    if (sign > 0
        && ((*dur).years < 0.0
            || (*dur).months < 0.0
            || (*dur).weeks < 0.0
            || (*time).days < 0.0
            || (*time).hours < 0.0
            || (*time).minutes < 0.0
            || (*time).seconds < 0.0
            || (*time).milliseconds < 0.0
            || (*time).microseconds < 0.0
            || (*time).nanoseconds < 0.0))
        || (sign < 0
            && ((*dur).years > 0.0
                || (*dur).months > 0.0
                || (*dur).weeks > 0.0
                || (*time).days > 0.0
                || (*time).hours > 0.0
                || (*time).minutes > 0.0
                || (*time).seconds > 0.0
                || (*time).milliseconds > 0.0
                || (*time).microseconds > 0.0
                || (*time).nanoseconds > 0.0))
    {
        return false;
    }
    // 3. If abs(years) ≥ 2**32, return false.
    if abs_f64((*dur).years) >= IsValidDuration_kPower32Of2 {
        return false;
    }
    // 4. If abs(months) ≥ 2**32, return false.
    if abs_f64((*dur).months) >= IsValidDuration_kPower32Of2 {
        return false;
    }
    // 5. If abs(weeks) ≥ 2**32, return false.
    if abs_f64((*dur).weeks) >= IsValidDuration_kPower32Of2 {
        return false;
    }
    let mut allowed: isize = IsValidDuration_kPower53Of2;
    let mut in_seconds =
        abs_f64((*time).days * 86400.0 + (*time).hours * 3600.0 + (*time).minutes * 60.0 + (*time).seconds);
    if in_seconds >= allowed as f64 {
        return false;
    }
    allowed = rt::f64_to_isize(allowed as f64 - in_seconds);
    // Check the part > 1 seconds.
    in_seconds = rt::math::floor(abs_f64((*time).milliseconds / 1e3))
        + rt::math::floor(abs_f64((*time).microseconds / 1e6))
        + rt::math::floor(abs_f64((*time).nanoseconds / 1e9));
    if in_seconds >= allowed as f64 {
        return false;
    }
    allowed = rt::f64_to_isize(allowed as f64 - in_seconds);
    // Sum of the three remainings will surely < 3
    if allowed > 3 {
        return true;
    }
    allowed = allowed.wrapping_mul(1000000000);
    let remainders: isize = rt::f64_to_isize(
        abs_f64(rt::math::fmod((*time).milliseconds, 1e3f64)) * 1e06
            + abs_f64(rt::math::fmod((*time).microseconds, 1e6f64)) * 1e03
            + abs_f64(rt::math::fmod((*time).nanoseconds, 1e9f64)),
    );
    if remainders >= allowed {
        return false;
    }
    true
}

pub const IsValidDuration_kPower32Of2: f64 = 4294967296.0;

pub const IsValidDuration_kPower53Of2: isize = 1 << 53;

impl DurationRecord {
    // https://tc39.es/proposal-temporal/#sec-temporal-durationsign
    pub unsafe fn Sign(dur: *const Self) -> i32 {
        // 1. For each value v of « years, months, weeks, days, hours, minutes,
        // seconds, milliseconds, microseconds, nanoseconds », do a. If v < 0, return
        // −1. b. If v > 0, return 1.
        // 2. Return 0.
        if (*dur).years < 0.0 {
            return -1;
        }
        if (*dur).years > 0.0 {
            return 1;
        }
        if (*dur).months < 0.0 {
            return -1;
        }
        if (*dur).months > 0.0 {
            return 1;
        }
        if (*dur).weeks < 0.0 {
            return -1;
        }
        if (*dur).weeks > 0.0 {
            return 1;
        }
        let time: *const TimeDurationRecord = &raw const (*dur).time_duration;
        if (*time).days < 0.0 {
            return -1;
        }
        if (*time).days > 0.0 {
            return 1;
        }
        if (*time).hours < 0.0 {
            return -1;
        }
        if (*time).hours > 0.0 {
            return 1;
        }
        if (*time).minutes < 0.0 {
            return -1;
        }
        if (*time).minutes > 0.0 {
            return 1;
        }
        if (*time).seconds < 0.0 {
            return -1;
        }
        if (*time).seconds > 0.0 {
            return 1;
        }
        if (*time).milliseconds < 0.0 {
            return -1;
        }
        if (*time).milliseconds > 0.0 {
            return 1;
        }
        if (*time).microseconds < 0.0 {
            return -1;
        }
        if (*time).microseconds > 0.0 {
            return 1;
        }
        if (*time).nanoseconds < 0.0 {
            return -1;
        }
        if (*time).nanoseconds > 0.0 {
            return 1;
        }
        0
    }
}

impl TimeDurationRecord {
    // https://tc39.es/proposal-temporal/#sec-temporal-createtimedurationrecord
    pub unsafe fn Create(
        isolate: *mut Isolate,
        days: f64,
        hours: f64,
        minutes: f64,
        seconds: f64,
        milliseconds: f64,
        microseconds: f64,
        nanoseconds: f64,
    ) -> Maybe_TimeDurationRecord {
        // 1. If ! IsValidDuration(0, 0, 0, days, hours, minutes, seconds,
        // milliseconds, microseconds, nanoseconds) is false, throw a RangeError
        // exception.
        let record = Self { days, hours, minutes, seconds, milliseconds, microseconds, nanoseconds };
        if !IsValidDuration(isolate, &DurationRecord { years: 0.0, months: 0.0, weeks: 0.0, time_duration: record }) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_18(
                            Isolate::factory(isolate),
                            c"Invalid duration.".as_ptr() as *const [i8; 18],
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
            return Maybe_TimeDurationRecord::new(kNullMaybe);
        }
        // 2. Return the Record { [[Days]]: ℝ(𝔽(days)), [[Hours]]: ℝ(𝔽(hours)),
        // [[Minutes]]: ℝ(𝔽(minutes)), [[Seconds]]: ℝ(𝔽(seconds)), [[Milliseconds]]:
        // ℝ(𝔽(milliseconds)), [[Microseconds]]: ℝ(𝔽(microseconds)), [[Nanoseconds]]:
        // ℝ(𝔽(nanoseconds)) }.
        Just_TimeDurationRecord(&raw const record)
    }
}

impl DurationRecord {
    // https://tc39.es/proposal-temporal/#sec-temporal-createdurationrecord
    pub unsafe fn Create(
        isolate: *mut Isolate,
        years: f64,
        months: f64,
        weeks: f64,
        days: f64,
        hours: f64,
        minutes: f64,
        seconds: f64,
        milliseconds: f64,
        microseconds: f64,
        nanoseconds: f64,
    ) -> Maybe_DurationRecord {
        // 1. If ! IsValidDuration(years, months, weeks, days, hours, minutes,
        // seconds, milliseconds, microseconds, nanoseconds) is false, throw a
        // RangeError exception.
        let record = Self {
            years,
            months,
            weeks,
            time_duration: TimeDurationRecord {
                days,
                hours,
                minutes,
                seconds,
                milliseconds,
                microseconds,
                nanoseconds,
            },
        };
        if !IsValidDuration(isolate, &raw const record) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_String_(
                        Isolate::factory(isolate__),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars_18(
                            Isolate::factory(isolate),
                            c"Invalid duration.".as_ptr() as *const [i8; 18],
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
            return Maybe_DurationRecord::new(kNullMaybe);
        }
        // 2. Return the Record { [[Years]]: ℝ(𝔽(years)), [[Months]]: ℝ(𝔽(months)),
        // [[Weeks]]: ℝ(𝔽(weeks)), [[Days]]: ℝ(𝔽(days)), [[Hours]]: ℝ(𝔽(hours)),
        // [[Minutes]]: ℝ(𝔽(minutes)), [[Seconds]]: ℝ(𝔽(seconds)), [[Milliseconds]]:
        // ℝ(𝔽(milliseconds)), [[Microseconds]]: ℝ(𝔽(microseconds)), [[Nanoseconds]]:
        // ℝ(𝔽(nanoseconds)) }.
        Just_DurationRecord(&raw const record)
    }
}

// https://tc39.es/proposal-temporal/#sec-todurationrecord-deleted
pub unsafe fn ToDurationRecord(
    isolate: *mut Isolate,
    temporal_duration_like_obj: DirectHandle_Object,
    input: *const DurationRecord,
) -> Maybe_DurationRecord {
    // 1. If Type(temporalDurationLike) is not Object, then
    if !IsJSReceiver(temporal_duration_like_obj.op_deref()) {
        let isolate__ = isolate;
        Isolate::Throw(
            isolate__,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate__),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_37(
                        Isolate::factory(isolate),
                        c"Duration argument must be an object.".as_ptr() as *const [i8; 37],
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
        return Maybe_DurationRecord::new(kNullMaybe);
    }
    let temporal_duration_like =
        Cast_JSReceiver_Object_DirectHandle(temporal_duration_like_obj, SourceLocation::CurrentIfDebug());
    // 2. Let result be a new partial Duration Record with each field set to
    // undefined.
    let mut result = *input;
    // 3. Let any be false.
    let mut any: bool = false;
    if !Maybe_bool::To(
        &IterateDurationRecordFieldsTable(
            isolate,
            temporal_duration_like,
            ToDurationRecord_Lambda::to_fn(&ToDurationRecord_Lambda { _empty: 0 }),
            &raw mut result,
        ),
        &raw mut any,
    ) {
        return Maybe_DurationRecord::new(kNullMaybe);
    }
    // 5. If any is false, then
    if !any {
        let isolate___2 = isolate;
        Isolate::Throw(
            isolate___2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::NewTypeError_Handle_String_(
                    Isolate::factory(isolate___2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars_61(
                        Isolate::factory(isolate),
                        c"Duration argument must contain at least one date/time field.".as_ptr() as *const [i8; 61],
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
        return Maybe_DurationRecord::new(kNullMaybe);
    }
    // 6. Return result.
    Just_DurationRecord(&raw const result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToDurationRecord_Lambda {
    pub _empty: u8,
}

impl ToDurationRecord_Lambda {
    #[inline]
    pub unsafe fn __invoke(
        isolate: *mut Isolate,
        temporal_duration_like: DirectHandle_JSReceiver,
        prop: DirectHandle_String_,
        field: *mut f64,
    ) -> Maybe_bool {
        Self::call(std::ptr::null::<Self>(), isolate, temporal_duration_like, prop, field)
    }

    pub unsafe fn __invoke_plain(p0: *mut Isolate, p1: usize, p2: usize, p3: *mut f64) -> Maybe_bool {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, usize, usize, *mut f64) -> Maybe_bool> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        isolate: *mut Isolate,
        temporal_duration_like: DirectHandle_JSReceiver,
        prop: DirectHandle_String_,
        field: *mut f64,
    ) -> Maybe_bool {
        let mut not_undefined: bool = false;
        let mut val = DirectHandle_Object::new();
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            temporal_duration_like,
            DirectHandle_Name::new_String__DirectHandle_String_(prop),
        )
        .To_Object_DirectHandle_Object_ptr(&raw mut val)
        {
            return Maybe_bool::new_NullMaybeType(kNullMaybe);
        }
        if !IsUndefined(val.op_deref()) {
            not_undefined = true;
            if !Maybe_f64::To(&ToIntegerWithoutRounding(isolate, val), field) {
                return Maybe_bool::new_NullMaybeType(kNullMaybe);
            }
        }
        Just_bool(not_undefined)
    }
}

// https://tc39.es/proposal-temporal/#sec-temporal-time-duration-records
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TimeDurationRecord {
    pub days: f64,
    pub hours: f64,
    pub minutes: f64,
    pub seconds: f64,
    pub milliseconds: f64,
    pub microseconds: f64,
    pub nanoseconds: f64,
}

// https://tc39.es/proposal-temporal/#sec-temporal-duration-records
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationRecord {
    pub years: f64,
    pub months: f64,
    pub weeks: f64,
    pub time_duration: TimeDurationRecord,
}
