// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-helpers.cc, src/objects/js-temporal-helpers.h

use crate::include::v8_maybe::{Maybe, kNullMaybe, v8_Just_T_140_39007, v8_Just_T_140_d378b, v8_Just_T_148_b0ff5};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::abs::abs_f64;
use crate::lib::__math::traits::isfinite_f64;
use crate::lib::__utility::pair::pair_DirectHandle_String__f64_ptr;
use crate::lib::array::__Cr_array_b7f31;
use crate::src::common::globals::allocation_type;
use crate::src::common::message_template::message_template;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandle_Number};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsJSReceiver;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::{IsNaN, Object};
use crate::src::objects::oddball_predicates::IsUndefined;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::objects::union::internal_Union_e13b5;

/// https://tc39.es/proposal-temporal/#sec-isintegralnumber
pub unsafe fn IsIntegralNumber(isolate: *mut Isolate, argument: DirectHandle<Object>) -> bool {
    // 1. If Type(argument) is not Number, return false.
    if !IsNumber(argument.internal_op_deref_const_1a7e3()) {
        return false;
    }
    // 2. If argument is NaN, +∞𝔽, or -∞𝔽, return false.
    let number = Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
        internal_Union_e13b5<Smi, HeapNumber>,
    >(
        argument.internal_op_deref_const_1a7e3(),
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

/// https://tc39.es/proposal-temporal/#sec-temporal-tointegerwithoutrounding
pub unsafe fn ToIntegerWithoutRounding(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandle_Number::new();
    if !Object::ToNumber_Object_DirectHandle(isolate, argument).internal_To_T_const_289_0bbc7(&raw mut number) {
        return Maybe::<f64>::v8_new_NullMaybeType_8307c(kNullMaybe);
    }
    // 2. If number is NaN, +0𝔽, or −0𝔽 return 0.
    if IsNaN(number.internal_op_deref_const_8c205().base)
        || Object::NumberValue_Tagged_Number(number.internal_op_deref_const_8c205()) == 0.0
    {
        return v8_Just_T_148_b0ff5::<f64>(0.0);
    }
    // 3. If IsIntegralNumber(number) is false, throw a RangeError exception.
    if !IsIntegralNumber(isolate, DirectHandle::<Object>::new_T_669::<internal_Union_e13b5<Smi, HeapNumber>>(number)) {
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<21>(
                        Isolate::factory(isolate),
                        c"Number not integral.".as_ptr() as *const [i8; 21],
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
    // 4. Return ℝ(number).
    v8_Just_T_148_b0ff5::<f64>(Object::NumberValue_Tagged_Number(number.internal_op_deref_const_8c205()))
}

/// Helper function to loop through Table 8 Duration Record Fields
/// This function implement
/// "For each row of Table 8, except the header row, in table order, do"
/// loop. It is designed to be used to implement the common part of
/// ToPartialDuration, ToTemporalDurationRecord
pub unsafe fn IterateDurationRecordFieldsTable(
    isolate: *mut Isolate,
    temporal_duration_like: DirectHandle<JSReceiver>,
    RowFunction: Option<unsafe fn(*mut Isolate, usize, usize, *mut f64) -> Maybe<bool>>,
    record: *mut DurationRecord,
) -> Maybe<bool> {
    let factory = Isolate::factory(isolate);
    let mut table8 = __Cr_array_b7f31::<pair_DirectHandle_String__f64_ptr, 10> {
        __elems_: [
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_days_string_df867(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.days,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_hours_string_be513(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.hours,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_microseconds_string_d94e2(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.microseconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_milliseconds_string_ad944(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.milliseconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_minutes_string_76c04(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.minutes,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_months_string_69e10(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).months,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_nanoseconds_string_a0ec9(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.nanoseconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_seconds_string_f6e82(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.seconds,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_weeks_string_f341a(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).weeks,
            ),
            pair_DirectHandle_String__f64_ptr::new_a510(
                FactoryBase::<Factory>::internal_years_string_9a6de(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).years,
            ),
        ],
    };
    // x. Let any be false.
    let mut any = false;
    // x+1. For each row of Table 8, except the header row, in table order, do
    for row in rt::each(
        __Cr_array_b7f31::<pair_DirectHandle_String__f64_ptr, 10>::begin(&raw mut table8).__i_,
        __Cr_array_b7f31::<pair_DirectHandle_String__f64_ptr, 10>::end(&raw mut table8).__i_,
    ) {
        let mut result = false;
        // row.first is prop: the Property Name value of the current row
        // row.second is the address of result's field whose name is the Field Name
        // value of the current row
        if !Maybe::<bool>::v8_To_T_const_78c1d(
            &rt::known(RowFunction)(
                isolate,
                rt::same_bytes(temporal_duration_like),
                rt::same_bytes((*row).first),
                (*row).second,
            ),
            &raw mut result,
        ) {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        any |= result;
    }
    v8_Just_T_140_d378b::<bool>(any)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-isvalidduration
pub unsafe fn IsValidDuration(isolate: *mut Isolate, dur: *const DurationRecord) -> bool {
    // 1. Let sign be ! DurationSign(years, months, weeks, days, hours, minutes,
    // seconds, milliseconds, microseconds, nanoseconds).
    let sign = DurationRecord::Sign(dur);
    // 2. For each value v of « years, months, weeks, days, hours, minutes,
    // seconds, milliseconds, microseconds, nanoseconds », do a. If v is not
    // finite, return false. b. If v < 0 and sign > 0, return false. c. If v > 0
    // and sign < 0, return false.
    // 3. Return true.
    let time = &raw const (*dur).time_duration;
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
    // 6. Let normalizedSeconds be days × 86,400 + hours × 3600 + minutes × 60 +
    // seconds + ℝ(𝔽(milliseconds)) × 10**-3 + ℝ(𝔽(microseconds)) × 10**-6 +
    // ℝ(𝔽(nanoseconds)) × 10**-9.
    // 7. NOTE: The above step cannot be implemented directly using floating-point
    // arithmetic. Multiplying by 10**-3, 10**-6, and 10**-9 respectively may be
    // imprecise when milliseconds, microseconds, or nanoseconds is an unsafe
    // integer. This multiplication can be implemented in C++ with an
    // implementation of std::remquo() with sufficient bits in the quotient.
    // String manipulation will also give an exact result, since the
    // multiplication is by a power of 10.
    // 8. If abs(normalizedSeconds) ≥ 2**53, return false.

    let mut allowed = IsValidDuration_kPower53Of2;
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
    allowed = allowed.wrapping_mul(1000000000); // convert to ns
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
    /// https://tc39.es/proposal-temporal/#sec-temporal-durationsign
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
        let time = &raw const (*dur).time_duration;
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
    /// https://tc39.es/proposal-temporal/#sec-temporal-createtimedurationrecord
    pub unsafe fn Create(
        isolate: *mut Isolate,
        days: f64,
        hours: f64,
        minutes: f64,
        seconds: f64,
        milliseconds: f64,
        microseconds: f64,
        nanoseconds: f64,
    ) -> Maybe<Self> {
        // 1. If ! IsValidDuration(0, 0, 0, days, hours, minutes, seconds,
        // milliseconds, microseconds, nanoseconds) is false, throw a RangeError
        // exception.
        let record = Self { days, hours, minutes, seconds, milliseconds, microseconds, nanoseconds };
        if !IsValidDuration(isolate, &DurationRecord { years: 0.0, months: 0.0, weeks: 0.0, time_duration: record }) {
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<18>(
                            Isolate::factory(isolate),
                            c"Invalid duration.".as_ptr() as *const [i8; 18],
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
            return Maybe::<Self>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        // 2. Return the Record { [[Days]]: ℝ(𝔽(days)), [[Hours]]: ℝ(𝔽(hours)),
        // [[Minutes]]: ℝ(𝔽(minutes)), [[Seconds]]: ℝ(𝔽(seconds)), [[Milliseconds]]:
        // ℝ(𝔽(milliseconds)), [[Microseconds]]: ℝ(𝔽(microseconds)), [[Nanoseconds]]:
        // ℝ(𝔽(nanoseconds)) }.
        v8_Just_T_140_39007::<Self>(&raw const record)
    }
}

impl DurationRecord {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createdurationrecord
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
    ) -> Maybe<Self> {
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
            let isolate_2 = isolate;
            Isolate::Throw(
                isolate_2,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<String_>(
                        Isolate::factory(isolate_2),
                        message_template::kTemporal,
                        Factory::NewStringFromStaticChars::<18>(
                            Isolate::factory(isolate),
                            c"Invalid duration.".as_ptr() as *const [i8; 18],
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
            return Maybe::<Self>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
        }
        // 2. Return the Record { [[Years]]: ℝ(𝔽(years)), [[Months]]: ℝ(𝔽(months)),
        // [[Weeks]]: ℝ(𝔽(weeks)), [[Days]]: ℝ(𝔽(days)), [[Hours]]: ℝ(𝔽(hours)),
        // [[Minutes]]: ℝ(𝔽(minutes)), [[Seconds]]: ℝ(𝔽(seconds)), [[Milliseconds]]:
        // ℝ(𝔽(milliseconds)), [[Microseconds]]: ℝ(𝔽(microseconds)), [[Nanoseconds]]:
        // ℝ(𝔽(nanoseconds)) }.
        v8_Just_T_140_39007::<Self>(&raw const record)
    }
}

/// https://tc39.es/proposal-temporal/#sec-todurationrecord-deleted
pub unsafe fn ToDurationRecord(
    isolate: *mut Isolate,
    temporal_duration_like_obj: DirectHandle<Object>,
    input: *const DurationRecord,
) -> Maybe<DurationRecord> {
    // 1. If Type(temporalDurationLike) is not Object, then
    if !IsJSReceiver(temporal_duration_like_obj.internal_op_deref_const_1a7e3()) {
        // a. Throw a TypeError exception.
        let isolate_2 = isolate;
        Isolate::Throw(
            isolate_2,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_2),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<37>(
                        Isolate::factory(isolate),
                        c"Duration argument must be an object.".as_ptr() as *const [i8; 37],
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
        return Maybe::<DurationRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    let temporal_duration_like = internal_Cast_T_SourceLocation_520_cef79::<Object, JSReceiver>(
        temporal_duration_like_obj,
        SourceLocation::CurrentIfDebug(),
    );
    // 2. Let result be a new partial Duration Record with each field set to
    // undefined.
    let mut result = *input;
    // 3. Let any be false.
    let mut any = false;
    // Table 8: Duration Record Fields
    // #table-temporal-duration-record-fields
    // 4. For each row of Table 8, except the header row, in table order, do
    if !Maybe::<bool>::v8_To_T_const_78c1d(
        &IterateDurationRecordFieldsTable(
            isolate,
            temporal_duration_like,
            ToDurationRecord_Lambda::to_fn(&ToDurationRecord_Lambda { _empty: 0 }),
            &raw mut result,
        ),
        &raw mut any,
    ) {
        // a. Let prop be the Property value of the current row.
        // b. Let val be ? Get(temporalDurationLike, prop).
        // c. If val is not undefined, then
        // i. Set any to true.
        // ii. Let val be 𝔽(? ToIntegerWithoutRounding(val)).
        // iii. Set result's field whose name is the Field Name value of
        // the current row to val.
        return Maybe::<DurationRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 5. If any is false, then
    if !any {
        // a. Throw a TypeError exception.
        let isolate_3 = isolate;
        Isolate::Throw(
            isolate_3,
            Tagged_Object::new_TaggedImpl_1_usize(
                Factory::internal_NewTypeError_MessageTemplate_T_1094_7a845::<String_>(
                    Isolate::factory(isolate_3),
                    message_template::kTemporal,
                    Factory::NewStringFromStaticChars::<61>(
                        Isolate::factory(isolate),
                        c"Duration argument must contain at least one date/time field.".as_ptr() as *const [i8; 61],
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
        return Maybe::<DurationRecord>::v8_new_NullMaybeType_7b0d5(kNullMaybe);
    }
    // 6. Return result.
    v8_Just_T_140_39007::<DurationRecord>(&raw const result)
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
        temporal_duration_like: DirectHandle<JSReceiver>,
        prop: DirectHandle<String_>,
        field: *mut f64,
    ) -> Maybe<bool> {
        Self::call(std::ptr::null::<Self>(), isolate, temporal_duration_like, prop, field)
    }

    pub unsafe fn __invoke_plain(p0: *mut Isolate, p1: usize, p2: usize, p3: *mut f64) -> Maybe<bool> {
        Self::__invoke(p0, rt::same_bytes(p1), rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, usize, usize, *mut f64) -> Maybe<bool>> {
        Some(Self::__invoke_plain)
    }

    #[inline]
    pub unsafe fn call(
        this: *const Self,
        isolate: *mut Isolate,
        temporal_duration_like: DirectHandle<JSReceiver>,
        prop: DirectHandle<String_>,
        field: *mut f64,
    ) -> Maybe<bool> {
        let mut not_undefined = false;
        // a. Let prop be the Property value of the current row.
        let mut val = DirectHandle::<Object>::new();
        // b. Let val be ? Get(temporalDurationLike, prop).
        if !JSReceiver::GetProperty_DirectHandle_Name(
            isolate,
            temporal_duration_like,
            DirectHandle::<Name>::new_T_669::<String_>(prop),
        )
        .internal_To_T_const_85_50569(&raw mut val)
        {
            return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
        }
        // c. If val is not undefined, then
        if !IsUndefined(val.internal_op_deref_const_1a7e3()) {
            // i. Set any to true.
            not_undefined = true;
            // ii. Let val be 𝔽(? ToIntegerWithoutRounding(val)).
            // iii. Set result's field whose name is the Field Name value of
            // the current row to val.
            if !Maybe::<f64>::v8_To_T_const_78c1d(&ToIntegerWithoutRounding(isolate, val), field) {
                return Maybe::<bool>::v8_new_NullMaybeType_ee4c0(kNullMaybe);
            }
        }
        v8_Just_T_140_d378b::<bool>(not_undefined)
    }
}

// For Intl.DurationFormat

/// https://tc39.es/proposal-temporal/#sec-temporal-time-duration-records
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

/// https://tc39.es/proposal-temporal/#sec-temporal-duration-records
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DurationRecord {
    pub years: f64,
    pub months: f64,
    pub weeks: f64,
    pub time_duration: TimeDurationRecord,
}
