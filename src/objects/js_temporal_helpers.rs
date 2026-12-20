// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-helpers.cc, src/objects/js-temporal-helpers.h

use crate::include::v8_maybe::{Maybe, NULL_MAYBE, just, just_3, just_move};
use crate::lib::array::array;
use crate::lib::math::{abs_f64, isfinite_f64};
use crate::lib::utility::PairStringDirectHandleF64;
use crate::src::common::globals::AllocationType;
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_2};
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, DirectHandleHeapNumber};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::is_js_receiver;
use crate::src::objects::js_objects::JSReceiver;
use crate::src::objects::name::Name;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::{Object, is_nan};
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{TaggedNumber, TaggedObject};
use crate::src::objects::union::Union;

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

/// https://tc39.es/proposal-temporal/#sec-isintegralnumber
pub unsafe fn is_integral_number(isolate: *mut Isolate, argument: DirectHandle<Object>) -> bool {
    // 1. If Type(argument) is not Number, return false.
    if !is_number(argument.deref_object()) {
        return false;
    }
    // 2. If argument is NaN, +∞𝔽, or -∞𝔽, return false.
    let number = Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
        argument.deref_object(),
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
pub unsafe fn to_integer_without_rounding(isolate: *mut Isolate, argument: DirectHandle<Object>) -> Maybe<f64> {
    // 1. Let number be ? ToNumber(argument).
    let mut number = DirectHandleHeapNumber::new();
    if !Object::to_number_object_direct_handle(isolate, argument).to(&raw mut number) {
        return Maybe::<f64>::from_null_maybe_type_f64(NULL_MAYBE);
    }
    // 2. If number is NaN, +0𝔽, or −0𝔽 return 0.
    if is_nan(number.deref_3().base) || Object::number_value(number.deref_3()) == 0.0 {
        return just_move::<f64>(0.0);
    }
    // 3. If IsIntegralNumber(number) is false, throw a RangeError exception.
    if !is_integral_number(isolate, DirectHandle::<Object>::from_direct_handle_number(number)) {
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_range_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<21>(
                        Isolate::factory(isolate),
                        rt::literal(b"Number not integral.\0"),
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
    // 4. Return ℝ(number).
    just_move::<f64>(Object::number_value(number.deref_3()))
}

/// Helper function to loop through Table 8 Duration Record Fields
/// This function implement
/// "For each row of Table 8, except the header row, in table order, do"
/// loop. It is designed to be used to implement the common part of
/// ToPartialDuration, ToTemporalDurationRecord
pub unsafe fn iterate_duration_record_fields_table(
    isolate: *mut Isolate,
    temporal_duration_like: DirectHandle<JSReceiver>,
    row_function: Option<unsafe fn(*mut Isolate, usize, usize, *mut f64) -> Maybe<bool>>,
    record: *mut DurationRecord,
) -> Maybe<bool> {
    let factory = Isolate::factory(isolate);
    let mut table8 = array::<PairStringDirectHandleF64, 10> {
        __elems: [
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::days_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.days,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::hours_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.hours,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::microseconds_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.microseconds,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::milliseconds_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.milliseconds,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::minutes_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.minutes,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::months_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).months,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::nanoseconds_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.nanoseconds,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::seconds_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).time_duration.seconds,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::weeks_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).weeks,
            ),
            PairStringDirectHandleF64::with_u1_internalized_string(
                FactoryBase::<Factory>::years_string::<Isolate>(factory as *mut FactoryBase<Factory>),
                &raw mut (*record).years,
            ),
        ],
    };
    // x. Let any be false.
    let mut any = false;
    // x+1. For each row of Table 8, except the header row, in table order, do
    for row in rt::each(
        array::<PairStringDirectHandleF64, 10>::begin(&raw mut table8).__i,
        array::<PairStringDirectHandleF64, 10>::end(&raw mut table8).__i,
    ) {
        let mut result = false;
        // row.first is prop: the Property Name value of the current row
        // row.second is the address of result's field whose name is the Field Name
        // value of the current row
        if !Maybe::<bool>::to(
            &rt::known(row_function)(
                isolate,
                rt::same_bytes(temporal_duration_like),
                rt::same_bytes((*row).first),
                (*row).second,
            ),
            &raw mut result,
        ) {
            return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
        }
        any |= result;
    }
    just::<bool>(any)
}

/// https://tc39.es/proposal-temporal/#sec-temporal-isvalidduration
pub unsafe fn is_valid_duration(isolate: *mut Isolate, dur: *const DurationRecord) -> bool {
    // 1. Let sign be ! DurationSign(years, months, weeks, days, hours, minutes,
    // seconds, milliseconds, microseconds, nanoseconds).
    let sign = DurationRecord::sign(dur);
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
    if abs_f64((*dur).years) >= POWER32_OF2 {
        return false;
    }
    // 4. If abs(months) ≥ 2**32, return false.
    if abs_f64((*dur).months) >= POWER32_OF2 {
        return false;
    }
    // 5. If abs(weeks) ≥ 2**32, return false.
    if abs_f64((*dur).weeks) >= POWER32_OF2 {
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

    let mut allowed = POWER53_OF2;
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

pub const POWER32_OF2: f64 = 4294967296.0;

pub const POWER53_OF2: isize = 1 << 53;

impl DurationRecord {
    /// https://tc39.es/proposal-temporal/#sec-temporal-durationsign
    pub unsafe fn sign(dur: *const Self) -> i32 {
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
    pub unsafe fn create(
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
        // milliseconds, microseconds, nanoseconds) is false, throw a range_error
        // exception.
        let record = Self { days, hours, minutes, seconds, milliseconds, microseconds, nanoseconds };
        if !is_valid_duration(isolate, &DurationRecord { years: 0.0, months: 0.0, weeks: 0.0, time_duration: record }) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<18>(
                            Isolate::factory(isolate),
                            rt::literal(b"Invalid duration.\0"),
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
        // 2. Return the Record { [[Days]]: ℝ(𝔽(days)), [[Hours]]: ℝ(𝔽(hours)),
        // [[Minutes]]: ℝ(𝔽(minutes)), [[Seconds]]: ℝ(𝔽(seconds)), [[Milliseconds]]:
        // ℝ(𝔽(milliseconds)), [[Microseconds]]: ℝ(𝔽(microseconds)), [[Nanoseconds]]:
        // ℝ(𝔽(nanoseconds)) }.
        just_3::<Self>(&raw const record)
    }
}

impl DurationRecord {
    /// https://tc39.es/proposal-temporal/#sec-temporal-createdurationrecord
    pub unsafe fn create(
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
        // range_error exception.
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
        if !is_valid_duration(isolate, &raw const record) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_string(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars::<18>(
                            Isolate::factory(isolate),
                            rt::literal(b"Invalid duration.\0"),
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
        // 2. Return the Record { [[Years]]: ℝ(𝔽(years)), [[Months]]: ℝ(𝔽(months)),
        // [[Weeks]]: ℝ(𝔽(weeks)), [[Days]]: ℝ(𝔽(days)), [[Hours]]: ℝ(𝔽(hours)),
        // [[Minutes]]: ℝ(𝔽(minutes)), [[Seconds]]: ℝ(𝔽(seconds)), [[Milliseconds]]:
        // ℝ(𝔽(milliseconds)), [[Microseconds]]: ℝ(𝔽(microseconds)), [[Nanoseconds]]:
        // ℝ(𝔽(nanoseconds)) }.
        just_3::<Self>(&raw const record)
    }
}

/// https://tc39.es/proposal-temporal/#sec-todurationrecord-deleted
pub unsafe fn to_duration_record(
    isolate: *mut Isolate,
    temporal_duration_like_obj: DirectHandle<Object>,
    input: *const DurationRecord,
) -> Maybe<DurationRecord> {
    // 1. If Type(temporalDurationLike) is not Object, then
    if !is_js_receiver(temporal_duration_like_obj.deref_object()) {
        // a. Throw a TypeError exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<37>(
                        Isolate::factory(isolate),
                        rt::literal(b"Duration argument must be an object.\0"),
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
    let temporal_duration_like =
        cast::<DirectHandle<Object>, DirectHandle<JSReceiver>, JSReceiver, Object>(temporal_duration_like_obj);
    // 2. Let result be a new partial Duration Record with each field set to
    // undefined.
    let mut result = *input;
    // 3. Let any be false.
    let mut any = false;
    // Table 8: Duration Record Fields
    // #table-temporal-duration-record-fields
    // 4. For each row of Table 8, except the header row, in table order, do
    if !Maybe::<bool>::to(
        &iterate_duration_record_fields_table(
            isolate,
            temporal_duration_like,
            ToDurationRecordClosure::to_fn(&ToDurationRecordClosure { _empty: 0 }),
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
        return Maybe::from_null_maybe_type_null_maybe_type_2(NULL_MAYBE);
    }
    // 5. If any is false, then
    if !any {
        // a. Throw a TypeError exception.
        Isolate::throw(
            isolate,
            TaggedObject::from_tagged_impl(
                Factory::new_type_error_with_args_string(
                    Isolate::factory(isolate),
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars::<61>(
                        Isolate::factory(isolate),
                        rt::literal(b"Duration argument must contain at least one date/time field.\0"),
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
    // 6. Return result.
    just_3::<DurationRecord>(&raw const result)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToDurationRecordClosure {
    pub _empty: u8,
}

impl ToDurationRecordClosure {
    #[inline]
    pub unsafe fn __invoke(
        isolate: *mut Isolate,
        temporal_duration_like: DirectHandle<JSReceiver>,
        prop: DirectHandle<String>,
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
        prop: DirectHandle<String>,
        field: *mut f64,
    ) -> Maybe<bool> {
        let mut not_undefined = false;
        // a. Let prop be the Property value of the current row.
        let mut val = DirectHandle::<Object>::new();
        // b. Let val be ? Get(temporalDurationLike, prop).
        assign_return_on_exception_2!(
            &raw mut val,
            JSReceiver::get_property(isolate, temporal_duration_like, DirectHandle::<Name>::from_direct_handle(prop))
        );
        // c. If val is not undefined, then
        if !is_undefined_object(val.deref_object()) {
            // i. Set any to true.
            not_undefined = true;
            // ii. Let val be 𝔽(? ToIntegerWithoutRounding(val)).
            // iii. Set result's field whose name is the Field Name value of
            // the current row to val.
            if !Maybe::<f64>::to(&to_integer_without_rounding(isolate, val), field) {
                return Maybe::<bool>::from_null_maybe_type_bool(NULL_MAYBE);
            }
        }
        just::<bool>(not_undefined)
    }
}
