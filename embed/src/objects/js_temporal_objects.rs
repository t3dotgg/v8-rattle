// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-objects-inl.h, src/objects/js-temporal-objects.cc, src/objects/js-temporal-objects.h
// What libv8.so has in another form than src/objects/js_temporal_objects.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;
use crate::lib::functional::{__policy_func, __policy_func_72, __policy_func_73};

/// Helper function to split the string into its two constituent encodings
/// and call two different functions depending on the encoding
pub unsafe fn handle_string_encodings<T: Copy>(
    ret: *mut result<T, TemporalError>,
    isolate: *mut Isolate,
    mut string: DirectHandle<String>,
    utf8_fn: *mut function_5<
        __policy_func<unsafe fn(*mut result<T, TemporalError>, *const __policy_storage, *mut string_view)>,
    >,
    utf16_fn: *mut function_5<
        __policy_func<unsafe fn(*mut result<T, TemporalError>, *const __policy_storage, *mut u16string_view)>,
    >,
) {
    string = String::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
    let no_gc = DisallowGarbageCollection::new();
    let mut flat = rt::room!(FlatContent);
    String::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
    if FlatContent::is_one_byte(&raw const flat) {
        let content = FlatContent::to_one_byte_vector(&raw const flat);
        // reinterpret_cast since std string types accept signed chars
        let view = string_view::with_value(content.data() as *const i8, content.size());
        function_5::call(ret, utf8_fn, view);
    } else {
        let content = FlatContent::to_uc16_vector(&raw const flat);
        let view = u16string_view::with_value(content.data(), content.size());
        function_5::call(ret, utf16_fn, view);
    }
}

/// https://tc39.es/proposal-temporal/#sec-temporal-systemutcepochnanoseconds
pub unsafe fn system_utc_epoch_nanoseconds(isolate: *mut Isolate) -> I128Nanoseconds {
    let context = DirectHandle::from_handle(Isolate::native_context(isolate));
    if !is_undefined_object(Context::temporal_get_epoch_nanoseconds_callback(
        context.arrow().arrow().arrow() as *const Context
    )) {
        let callback = to_c_data_api_temporal_host_system_utc_epoch_nanoseconds_callback_tag(
            isolate,
            Context::temporal_get_epoch_nanoseconds_callback(context.arrow().arrow().arrow() as *const Context),
        );
        let api_context = Utils::to_local_native_context(context);
        let ns_int: isize = rt::known(callback)(rt::same_bytes(api_context));
        let mut ns = Int128::from_isize(ns_int);
        return I128Nanoseconds {
            high: uint128_high64(Uint128::from_int128(ns)),
            low: uint128_low64(Uint128::from_int128(ns)),
        };
    }
    let object = V8::get_current_platform();
    let ms: f64 =
        ((**(object as *const *const PlatformVtable)).current_clock_time_milliseconds_high_resolution)(object);
    let mut int_part = 0.0f64;
    let frac_part: f64 = rt::math::modf(ms, &raw mut int_part);
    let mut ns = mul(Int128::from_isize(rt::f64_to_isize(int_part)), Int128::new(1_000_000));
    Int128::add_assign(&raw mut ns, Int128::from_isize(rt::f64_to_isize(rt::math::round(frac_part * 1e06))));
    I128Nanoseconds { high: uint128_high64(Uint128::from_int128(ns)), low: uint128_low64(Uint128::from_int128(ns)) }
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
) -> Maybe<unique_ptr<Duration, default_delete<Duration>>> {
    // 1. If item is an Object and item has an [[InitializedTemporalDuration]]
    // internal slot, then a. a. Return ! CreateTemporalDuration(item.[[Years]],
    // item.[[Months]], item.[[Weeks]], item.[[Days]], item.[[Hours]],
    // item.[[Minutes]], item.[[Seconds]], item.[[Milliseconds]],
    // item.[[Microseconds]], item.[[Nanoseconds]]).
    if is_js_temporal_duration(item.deref_object()) {
        let duration = cast::<JSTemporalDuration, Object, _, DirectHandle<JSTemporalDuration>>(item);
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return just_2(
            &mut rt::scoped(Duration::clone(CppGCManagedPtr::arrow_mut(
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
                    Factory::new_type_error_with_args_string_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::Temporal,
                        Factory::new_string_from_static_chars(
                            Isolate::factory(isolate),
                            rt::literal(b"Duration argument must be Duration or string.\0"),
                            AllocationType::Young,
                        ),
                    )
                    .deref()
                    .base
                    .base,
                ),
                ptr::null_mut(),
                false,
            );
            return Maybe::<unique_ptr<Duration, default_delete<Duration>>>::from_null_maybe_type_null_maybe_type_2(
                NULL_MAYBE,
            );
        }
        let str_ = cast::<String, Object, _, DirectHandle<String>>(item);
        // b. Let result be ? ParseTemporalDurationString(string).
        let mut rust_result = rt::room!(ResultDuration);
        {
            rt::temp!(
                t,
                function_5<__policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut string_view)>>
            );
            rt::temp!(
                t_2,
                function_5<__policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut u16string_view)>>
            );
            function_5::<__policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut string_view)>>::construct(t.p(), ToTemporalDurationRustClosure { _empty: 0 });
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<__policy_func<unsafe fn(*mut ResultDuration, *const __policy_storage, *mut u16string_view)>>::construct(t_2.p(), ToTemporalDurationRustClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        return extract_rust_result_unique_ptr(isolate, &raw mut rust_result);
    }
    rt::local!(partial = PartialDuration::construct());
    if !Maybe::to_ptr(&to_temporal_partial_duration_record(isolate, item), partial) {
        return Maybe::<unique_ptr<Duration, default_delete<Duration>>>::from_null_maybe_type_null_maybe_type_2(
            NULL_MAYBE,
        );
    }
    {
        rt::temp!(t, ResultDuration);
        Duration::from_partial_duration(t.p(), *partial);
        extract_rust_result_unique_ptr::<Duration>(isolate, t.live())
    }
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
        let instant = cast::<JSTemporalInstant, Object, _, DirectHandle<JSTemporalInstant>>(item);
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return construct_rust_wrapping_type(
            isolate,
            &mut rt::scoped(Instant::clone(CppGCManagedPtr::arrow_mut(
                &mut rt::scoped(JSTemporalInstant::wrapped_rust(instant.arrow().arrow().arrow())).0,
            )))
            .0,
        );
    } else if heap_object::is_js_temporal_zoned_date_time(item.deref_object()) {
        let zdt = cast::<JSTemporalZonedDateTime, Object, _, DirectHandle<JSTemporalZonedDateTime>>(item);
        let ns = ZonedDateTime::epoch_nanoseconds(CppGCManagedPtr::arrow_mut(
            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(zdt.arrow().arrow().arrow())).0,
        ));
        // i. Return !CreateTemporalInstant(item.[[EpochNanoseconds]]).
        return {
            rt::temp!(t, ResultInstant);
            Instant::try_new(t.p(), ns);
            construct_rust_wrapping_type_result::<JSTemporalInstant, _>(isolate, t.live())
        };
    }
    // c. Set item to ?ToPrimitive(item, STRING).
    let mut item_prim = DirectHandle::<Object>::new();
    if is_js_receiver(item.deref_object()) {
        assign_return_on_exception!(
            &raw mut item_prim,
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
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"Instant argument must be Instant or string.\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let item_string = cast::<String, Object, _, DirectHandle<String>>(item_prim);
    let mut rust_result = rt::room!(ResultInstant);
    {
        rt::temp!(
            t,
            function_5<__policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut string_view)>>
        );
        rt::temp!(
            t_2,
            function_5<__policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut u16string_view)>>
        );
        function_5::<__policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut string_view)>>::construct(t.p(), ToTemporalInstantClosure { _empty: 0 });
        handle_string_encodings(&raw mut rust_result, isolate, item_string, t.live(), {
            function_5::<__policy_func<unsafe fn(*mut ResultInstant, *const __policy_storage, *mut u16string_view)>>::construct(t_2.p(), ToTemporalInstantClosure_2 { _empty: 0 });
            t_2.live()
        });
    }
    let _rust_result = rt::guard(&raw mut rust_result);
    construct_rust_wrapping_type_result(isolate, &raw mut rust_result)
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
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"Time-like argument must be object or string\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = Map::instance_type(
        HeapObject::map(casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).arrow()).arrow(),
    );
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
                &mut rt::scoped(PlainTime::clone(CppGCManagedPtr::arrow_mut(
                    &mut rt::scoped(JSTemporalPlainTime::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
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
            if !Maybe::to_ptr(
                &to_temporal_time_record(isolate, item_recvr, method_name, Completeness::Complete),
                &raw mut record,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // e. Let resolvedOptions be ? GetOptionsObject(options).
            // f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            let mut overflow = ArithmeticOverflow::new();
            assign_return_on_exception_2!(
                &raw mut overflow,
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            // g. Set result to ? RegulateTime(result.[[Hour]], result.[[Minute]],
            // result.[[Second]], result.[[Millisecond]], result.[[Microsecond]],
            // result.[[Nanosecond]], overflow).
            if !Maybe::to_ptr(&TimeRecord::regulate(&raw mut record, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return {
                rt::temp!(t, ResultPlainTime);
                PlainTime::from_partial(t.p(), partial, optional::from_value_ref(overflow));
                construct_rust_wrapping_type_result::<JSTemporalPlainTime, _>(isolate, t.live())
            };
        }
        // (found in each branch above)
        let mut overflow = ArithmeticOverflow::new();
        // e. Let resolvedOptions be ?GetOptionsObject(options).
        // f. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        assign_return_on_exception_2!(
            &raw mut overflow,
            to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
        );
        {
            rt::temp!(t, ResultPlainTime);
            PlainTime::from_partial(t.p(), partial, optional::from_value_ref(overflow));
            construct_rust_wrapping_type_result::<JSTemporalPlainTime, _>(isolate, t.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars(
                        Isolate::factory(isolate),
                        rt::literal(b"Time-like argument must be object or string\0"),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        let mut rust_result = rt::room!(ResultPlainTime);
        {
            rt::temp!(
                t,
                function_5<__policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut string_view)>>
            );
            rt::temp!(
                t_2,
                function_5<
                    __policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut u16string_view)>,
                >
            );
            function_5::<__policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut string_view)>>::construct(t.p(), ToTemporalTimeClosure { _empty: 0 });
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<
                    __policy_func<unsafe fn(*mut ResultPlainTime, *const __policy_storage, *mut u16string_view)>,
                >::construct(t_2.p(), ToTemporalTimeClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        rt::scoped!(unique_ptr<PlainTime, default_delete<PlainTime>>, time = unique_ptr::<PlainTime, default_delete<PlainTime>>::new());
        move_return_on_exception!(&raw mut time, extract_rust_result_unique_ptr(isolate, &raw mut rust_result));
        read_and_discard_overflow!(options_obj, isolate, method_name);
        construct_rust_wrapping_type::<JSTemporalPlainTime, _>(isolate, &raw mut time)
    }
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
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"Date argument must be object or string.\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = Map::instance_type(
        HeapObject::map(casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).arrow()).arrow(),
    );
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
                &mut rt::scoped(PlainDate::clone(CppGCManagedPtr::arrow_mut(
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
            assign_return_on_exception_2!(
                &raw mut kind,
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
            // e. Let fields be ?PrepareCalendarFields(calendar, item, « year, month,
            // month-code, day», «», «»).
            rt::object!(fields = CombinedRecord::construct());
            if {
                rt::temp!(t, Maybe<CombinedRecord>);
                prepare_calendar_fields(t.p(), isolate, kind, item_recvr, ALL_DATE_FLAGS, RequiredFields::None);
                !Maybe::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut overflow = ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            assign_return_on_exception_2!(
                &raw mut overflow,
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            if !Maybe::to_ptr_2(&CombinedRecord::regulate(fields, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return {
                rt::temp!(t, ResultPlainDate);
                PlainDate::from_partial(t.p(), partial, optional::from_value_ref(overflow));
                construct_rust_wrapping_type_result::<JSTemporalPlainDate, _>(isolate, t.live())
            };
        }
        // (from each branch above)
        // i. Let resolvedOptions be ? GetOptionsObject(options).
        // ii. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        {
            rt::temp!(t, ResultPlainDate);
            PlainDate::from_partial(t.p(), partial, optional::from_nullopt_t(NULLOPT));
            construct_rust_wrapping_type_result::<JSTemporalPlainDate, _>(isolate, t.live())
        }
    } else {
        // a. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars(
                        Isolate::factory(isolate),
                        rt::literal(b"Date argument must be object or string.\0"),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust.

        rt::scoped!(unique_ptr<ParsedDate, default_delete<ParsedDate>>, date = unique_ptr::<ParsedDate, default_delete<ParsedDate>>::new());
        let mut rust_result = rt::room!(ResultParsedDate);
        {
            rt::temp!(
                t,
                function_5<__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)>>
            );
            rt::temp!(
                t_2,
                function_5<
                    __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)>,
                >
            );
            function_5::<__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)>>::construct(t.p(), ToTemporalDateClosure { _empty: 0 });
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<
                    __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)>,
                >::construct(t_2.p(), ToTemporalDateClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        move_return_on_exception!(&raw mut date, extract_rust_result_unique_ptr(isolate, &raw mut rust_result));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        {
            rt::temp!(t, ResultPlainDate);
            PlainDate::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<JSTemporalPlainDate, _>(isolate, t.live())
        }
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
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"DateTime argument must be object or string.\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = Map::instance_type(
        HeapObject::map(casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).arrow()).arrow(),
    );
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
                &mut rt::scoped(PlainDateTime::clone(CppGCManagedPtr::arrow_mut(
                    &mut rt::scoped(JSTemporalPlainDateTime::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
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
            assign_return_on_exception_2!(
                &raw mut kind,
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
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
                    flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                    RequiredFields::None,
                );
                !Maybe::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let mut overflow = ArithmeticOverflow::new();
            // f. Let resolvedOptions be ?GetOptionsObject(options).
            // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
            assign_return_on_exception_2!(
                &raw mut overflow,
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            if !Maybe::to_ptr_2(
                &CombinedRecord::regulate_partial_date_time(fields, isolate, overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            return {
                rt::temp!(t, ResultPlainDateTime);
                PlainDateTime::from_partial(t.p(), partial, optional::from_value_ref(overflow));
                construct_rust_wrapping_type_result::<JSTemporalPlainDateTime, _>(isolate, t.live())
            };
        }
        let mut overflow = ArithmeticOverflow::new();
        // f. Let resolvedOptions be ?GetOptionsObject(options).
        // g. f. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).
        assign_return_on_exception_2!(
            &raw mut overflow,
            to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
        );
        {
            rt::temp!(t, ResultPlainDateTime);
            PlainDateTime::from_partial(t.p(), partial, optional::from_value_ref(overflow));
            construct_rust_wrapping_type_result::<JSTemporalPlainDateTime, _>(isolate, t.live())
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars(
                        Isolate::factory(isolate),
                        rt::literal(b"DateTime argument must be object or string.\0"),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(unique_ptr<ParsedDateTime, default_delete<ParsedDateTime>>, date = unique_ptr::<ParsedDateTime, default_delete<ParsedDateTime>>::new());
        let mut rust_result = rt::room!(ResultParsedDateTime);
        {
            rt::temp!(
                t,
                function_5<
                    __policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut string_view)>,
                >
            );
            rt::temp!(
                t_2,
                function_5<
                    __policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut u16string_view)>,
                >
            );
            function_5::<__policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut string_view)>>::construct(t.p(), ToTemporalDateTimeClosure { _empty: 0 });
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<
                    __policy_func<unsafe fn(*mut ResultParsedDateTime, *const __policy_storage, *mut u16string_view)>,
                >::construct(t_2.p(), ToTemporalDateTimeClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        move_return_on_exception!(&raw mut date, extract_rust_result_unique_ptr(isolate, &raw mut rust_result));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        {
            rt::temp!(t, ResultPlainDateTime);
            PlainDateTime::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<JSTemporalPlainDateTime, _>(isolate, t.live())
        }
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
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"YearMonth argument must be object or string.\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = Map::instance_type(
        HeapObject::map(casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).arrow()).arrow(),
    );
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
                &mut rt::scoped(PlainYearMonth::clone(CppGCManagedPtr::arrow_mut(
                    &mut rt::scoped(JSTemporalPlainYearMonth::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            let mut kind = AnyCalendarKind::new();
            assign_return_on_exception_2!(
                &raw mut kind,
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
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
                !Maybe::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = ArithmeticOverflow::new();
            assign_return_on_exception_2!(
                &raw mut overflow,
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            let mut partial = *NULL_PARTIAL_DATE.p();
            if !Maybe::to_ptr_2(&CombinedRecord::regulate(fields, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // f. Let isoDate be ? CalendarYearMonthFromFields(calendar, fields,
            // overflow).
            //
            // g. Return !CreateTemporalYearMonth(isoDate, calendar).
            {
                rt::temp!(t, ResultPlainYearMonth);
                PlainYearMonth::from_partial(t.p(), partial, optional::from_value_ref(overflow));
                construct_rust_wrapping_type_result::<JSTemporalPlainYearMonth, _>(isolate, t.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars(
                        Isolate::factory(isolate),
                        rt::literal(b"YearMonth argument must be object or string.\0"),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(unique_ptr<ParsedDate, default_delete<ParsedDate>>, date = unique_ptr::<ParsedDate, default_delete<ParsedDate>>::new());
        let mut rust_result = rt::room!(ResultParsedDate);
        {
            rt::temp!(
                t,
                function_5<__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)>>
            );
            rt::temp!(
                t_2,
                function_5<
                    __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)>,
                >
            );
            function_5::<__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)>>::construct(t.p(), ToTemporalYearMonthClosure { _empty: 0 });
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<
                    __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)>,
                >::construct(t_2.p(), ToTemporalYearMonthClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        move_return_on_exception!(&raw mut date, extract_rust_result_unique_ptr(isolate, &raw mut rust_result));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        {
            rt::temp!(t, ResultPlainYearMonth);
            PlainYearMonth::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<JSTemporalPlainYearMonth, _>(isolate, t.live())
        }
    }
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
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"ZonedDateTime argument must be object or string.\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = Map::instance_type(
        HeapObject::map(casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).arrow()).arrow(),
    );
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
            assign_return_on_exception_2!(&raw mut options, get_zdt_options(isolate, options_obj, method_name));
            // vi. Return !CreateTemporalZonedDateTime(item.[[EpochNanoseconds]],
            // item.[[TimeZone]], item.[[Calendar]]).
            construct_rust_wrapping_type::<JSTemporalZonedDateTime, _>(
                isolate,
                &mut rt::scoped(ZonedDateTime::clone(CppGCManagedPtr::arrow_mut(
                    &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            assign_return_on_exception_2!(
                &raw mut kind,
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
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
                    flags::bitor(
                        flags::bitor(
                            flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                            calendar_fields_flag::OFFSET,
                        ),
                        calendar_fields_flag::TIME_ZONE,
                    ),
                    RequiredFields::TimeZone,
                );
                !Maybe::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // h. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
            // i. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
            // j. Perform ? GetTemporalOverflowOption(resolvedOptions).
            let mut options = ZDTOptions::new();
            assign_return_on_exception_2!(&raw mut options, get_zdt_options(isolate, options_obj, method_name));
            let mut partial = *NULL_PARTIAL_ZONED_DATE_TIME.p();
            if !Maybe::to_ptr(
                &CombinedRecord::regulate_partial_zoned_date_time(fields, isolate, options.overflow),
                &raw mut partial,
            ) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            {
                rt::temp!(t, ResultZonedDateTime);
                ZonedDateTime::from_partial_with_provider(
                    t.p(),
                    partial,
                    optional::from_value_ref(options.overflow),
                    optional::from_value_ref(options.disambiguation),
                    optional::from_value_ref(options.offset_option),
                    time_zone_provider(),
                );
                construct_rust_wrapping_type_result::<JSTemporalZonedDateTime, _>(isolate, t.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars(
                        Isolate::factory(isolate),
                        rt::literal(b"ZonedDateTime argument must be object or string.\0"),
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
        let mut rust_result = rt::room!(ResultParsedZonedDateTime);
        {
            rt::temp!(
                t,
                function_5<
                    __policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut string_view)>,
                >
            );
            rt::temp!(
                t_2,
                function_5<
                    __policy_func<
                        unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut u16string_view),
                    >,
                >
            );
            function_5::<
                __policy_func<unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut string_view)>,
            >::construct(t.p(), ToTemporalZonedDateTimeClosure { _empty: 0 });
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<
                    __policy_func<
                        unsafe fn(*mut ResultParsedZonedDateTime, *const __policy_storage, *mut u16string_view),
                    >,
                >::construct(t_2.p(), ToTemporalZonedDateTimeClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        move_return_on_exception!(&raw mut parsed, extract_rust_result_unique_ptr(isolate, &raw mut rust_result));
        // o. Perform ? GetTemporalDisambiguationOption(resolvedOptions).
        // p. Perform ? GetTemporalOffsetOption(resolvedOptions, reject).
        // q. Perform ? GetTemporalOverflowOption(resolvedOptions).
        let mut options = ZDTOptions::new();
        assign_return_on_exception_2!(&raw mut options, get_zdt_options(isolate, options_obj, method_name));
        // Rest of the steps handled in Rust
        {
            rt::temp!(t, ResultZonedDateTime);
            ZonedDateTime::from_parsed_with_provider(
                t.p(),
                parsed.deref(),
                options.disambiguation,
                options.offset_option,
                time_zone_provider(),
            );
            construct_rust_wrapping_type_result::<JSTemporalZonedDateTime, _>(isolate, t.live())
        }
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
        throw_new_error!(
            isolate,
            new_type_error_with_args_string_handle(
                MessageTemplate::Temporal,
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"MonthDay argument must be object or string.\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = Map::instance_type(
        HeapObject::map(casting::cast::<HeapObject, Object, _, TaggedHeapObject>(item.deref_object()).arrow()).arrow(),
    );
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
                &mut rt::scoped(PlainMonthDay::clone(CppGCManagedPtr::arrow_mut(
                    &mut rt::scoped(JSTemporalPlainMonthDay::wrapped_rust(cast.arrow().arrow().arrow())).0,
                )))
                .0,
            )
        } else {
            // b. Let calendar be ?GetTemporalCalendarIdentifierWithISODefault(item).
            let item_recvr = casting::cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(item);
            let mut kind = AnyCalendarKind::new();
            assign_return_on_exception_2!(
                &raw mut kind,
                get_temporal_calendar_identifier_with_iso_default(isolate, item_recvr)
            );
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
                    flags::bitor(
                        bitor(calendar_fields_flag::YEAR_FIELDS, calendar_fields_flag::MONTH_FIELDS),
                        calendar_fields_flag::DAY,
                    ),
                    RequiredFields::None,
                );
                !Maybe::move_to(t.live(), fields)
            } {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            // Remaining steps handled in Rust

            // e. Let overflow be ? GetTemporalOverflowOption(resolvedOptions).

            let mut overflow = ArithmeticOverflow::new();
            assign_return_on_exception_2!(
                &raw mut overflow,
                to_temporal_overflow_handle_undefined(isolate, options_obj, method_name)
            );
            // f. Let isoDate be ? CalendarMonthDayFromFields(calendar, fields,
            //    overflow).
            //
            // g. Return ! CreateTemporalMonthDay(isoDate, calendar).
            let mut partial = *NULL_PARTIAL_DATE.p();
            if !Maybe::to_ptr_2(&CombinedRecord::regulate(fields, isolate, overflow), &raw mut partial) {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            {
                rt::temp!(t, ResultPlainMonthDay);
                PlainMonthDay::from_partial(t.p(), partial, optional::from_value_ref(overflow));
                construct_rust_wrapping_type_result::<JSTemporalPlainMonthDay, _>(isolate, t.live())
            }
        }
    } else {
        // 3. If item is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars(
                        Isolate::factory(isolate),
                        rt::literal(b"MonthDay argument must be object or string.\0"),
                        AllocationType::Young
                    )
                )
            );
        }
        let str_ = casting::cast::<String, Object, _, DirectHandle<String>>(item);
        // Rest of the steps handled in Rust

        rt::scoped!(unique_ptr<ParsedDate, default_delete<ParsedDate>>, date = unique_ptr::<ParsedDate, default_delete<ParsedDate>>::new());
        let mut rust_result = rt::room!(ResultParsedDate);
        {
            rt::temp!(
                t,
                function_5<__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)>>
            );
            rt::temp!(
                t_2,
                function_5<
                    __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)>,
                >
            );
            function_5::<__policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut string_view)>>::construct(t.p(), ToTemporalMonthDayClosure { _empty: 0 });
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<
                    __policy_func<unsafe fn(*mut ResultParsedDate, *const __policy_storage, *mut u16string_view)>,
                >::construct(t_2.p(), ToTemporalMonthDayClosure_2 { _empty: 0 });
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        move_return_on_exception!(&raw mut date, extract_rust_result_unique_ptr(isolate, &raw mut rust_result));
        // 9. Perform ? GetTemporalOverflowOption(resolvedOptions).
        read_and_discard_overflow!(options_obj, isolate, method_name);
        {
            rt::temp!(t, ResultPlainMonthDay);
            PlainMonthDay::from_parsed(t.p(), date.deref());
            construct_rust_wrapping_type_result::<JSTemporalPlainMonthDay, _>(isolate, t.live())
        }
    }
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
        return just_2(&mut rt::scoped(RelativeTo::new()).0);
    }
    let relativeto_ident =
        FactoryBase::relative_to_string::<Isolate>(Isolate::factory(isolate) as *mut FactoryBase<Factory>);
    if !is_js_receiver(options.deref_object()) {
        // (get_options_object) 3. Throw a type_error exception.
        throw_new_error_2!(
            isolate,
            new_type_error_with_2_args_internalized_string_string(
                MessageTemplate::TemporalWithArg,
                Factory::new_string_from_static_chars::<23>(
                    Isolate::factory(isolate),
                    OPTION_MUST_BE_OBJECT.p(),
                    AllocationType::Young
                ),
                relativeto_ident
            )
        );
    }
    // 1. Let value be ?Get(options, "relativeTo").
    let mut value = DirectHandle::<Object>::new();
    if !JSReceiver::get_property(
        isolate,
        cast::<JSReceiver, Object, _, _>(options),
        DirectHandle::from_handle_internalized_string(relativeto_ident),
    )
    .to_direct_handle(&raw mut value)
    {
        return Maybe::from_null_maybe_type(NULL_MAYBE);
    }
    // 2. If value is undefined, return the Record { [[PlainRelativeTo]]:
    // undefined, [[ZonedRelativeTo]]: undefined }.
    if is_undefined_object(value.deref_object()) {
        return just_2(&mut rt::scoped(RelativeTo::new()).0);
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
                Factory::new_string_from_static_chars(
                    Isolate::factory(isolate),
                    rt::literal(b"relativeTo must be object or string.\0"),
                    AllocationType::Young
                )
            )
        );
    }
    let instance_type = Map::instance_type(
        HeapObject::map(cast::<HeapObject, Object, _, TaggedHeapObject>(value.deref_object()).arrow()).arrow(),
    );
    // 5. If value is an Object, then
    if instance_type::is_js_receiver(instance_type) {
        // a. If value has an [[InitializedTemporalZonedDateTime]] internal slot,
        // then
        if is_js_temporal_zoned_date_time(instance_type) {
            // i. Return the Record { [[PlainRelativeTo]]: undefined,
            // [[ZonedRelativeTo]]: value }.
            return just_2(
                &mut rt::scoped(RelativeTo::with_val_zoned_date_time(
                    shared_ptr::<ZonedDateTime, *const ZonedDateTime>::from_shared_ptr(
                        &mut rt::scoped(CppGCManagedPtr::as_shared_ptr_move(
                            &mut rt::scoped(JSTemporalZonedDateTime::wrapped_rust(
                                cast::<JSTemporalZonedDateTime, Object, _, DirectHandle<JSTemporalZonedDateTime>>(
                                    value,
                                )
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
            return just_2(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::<PlainDate, *const PlainDate>::from_shared_ptr(
                    &mut rt::scoped(CppGCManagedPtr::as_shared_ptr_move(
                        &mut rt::scoped(JSTemporalPlainDate::wrapped_rust(
                            cast::<JSTemporalPlainDate, Object, _, DirectHandle<JSTemporalPlainDate>>(value)
                                .arrow()
                                .arrow()
                                .arrow(),
                        ))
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
            let date_record =
                get_partial_date_js_temporal_plain_date_time(cast::<JSTemporalPlainDateTime, Object, _, _>(value));
            rt::scoped!(unique_ptr<PlainDate, default_delete<PlainDate>>, plain_date = unique_ptr::<PlainDate, default_delete<PlainDate>>::from_mutrtcvoid(ptr::null_mut()));
            if {
                rt::temp!(t, ResultPlainDate);
                rt::temp!(t_2, Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>>);
                PlainDate::from_partial(t.p(), date_record, optional::from_nullopt_t(NULLOPT));
                *t_2.p() = extract_rust_result_unique_ptr::<PlainDate>(isolate, t.live());
                !Maybe::move_to_unique_ptr(t_2.live(), &raw mut plain_date)
            } {
                return Maybe::from_null_maybe_type(NULL_MAYBE);
            }
            // ii. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return just_2(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::<PlainDate, *const PlainDate>::from_unique_ptr(
                    &raw mut plain_date,
                )))
                .0,
            );
        }
        // d. Let calendar be ? GetTemporalCalendarIdentifierWithISODefault(value).
        let mut kind = AnyCalendarKind::from_any_calendar_kind_value(AnyCalendarKind::ISO);
        let value_recvr = cast::<JSReceiver, Object, _, DirectHandle<JSReceiver>>(value);
        if !Maybe::to(&get_temporal_calendar_identifier_with_iso_default(isolate, value_recvr), &raw mut kind) {
            return Maybe::from_null_maybe_type(NULL_MAYBE);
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
                flags::bitor(
                    flags::bitor(
                        flags::bitor(ALL_DATE_FLAGS, calendar_fields_flag::TIME_FIELDS),
                        calendar_fields_flag::OFFSET,
                    ),
                    calendar_fields_flag::TIME_ZONE,
                ),
                RequiredFields::None,
            );
            !Maybe::move_to(t.live(), fields)
        } {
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
        if !Maybe::to_ptr(
            &CombinedRecord::regulate_partial_zoned_date_time(
                fields,
                isolate,
                ArithmeticOverflow::from_arithmetic_overflow_value(overflow),
            ),
            &raw mut partial,
        ) {
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // We use different construction methods for ZonedDateTime in these two
        // branches, so we've pulled steps 7-12 into this branch

        // 7. If timeZone is unset, then
        if !optional::to_bool_2(&raw const partial.timezone) {
            // a. Let plainDate be ? CreateTemporalDate(isoDate, calendar).
            rt::scoped!(unique_ptr<PlainDate, default_delete<PlainDate>>, plain_relative_to = unique_ptr::<PlainDate, default_delete<PlainDate>>::new());
            if {
                rt::temp!(t, ResultPlainDate);
                rt::temp!(t_2, Maybe<unique_ptr<PlainDate, default_delete<PlainDate>>>);
                PlainDate::from_partial(t.p(), partial.date, optional::from_value_5(overflow));
                *t_2.p() = extract_rust_result_unique_ptr::<PlainDate>(isolate, t.live());
                !Maybe::move_to_unique_ptr(t_2.live(), &raw mut plain_relative_to)
            } {
                return Maybe::from_null_maybe_type(NULL_MAYBE);
            }
            // b. Return the Record { [[PlainRelativeTo]]: plainDate,
            // [[ZonedRelativeTo]]: undefined }.
            return just_2(
                &mut rt::scoped(RelativeTo::with_val(shared_ptr::<PlainDate, *const PlainDate>::from_unique_ptr(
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

        rt::scoped!(unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>, zoned_relative_to = unique_ptr::<ZonedDateTime, default_delete<ZonedDateTime>>::new());
        if {
            rt::temp!(t, ResultZonedDateTime);
            rt::temp!(t_2, Maybe<unique_ptr<ZonedDateTime, default_delete<ZonedDateTime>>>);
            ZonedDateTime::from_partial_with_provider(
                t.p(),
                partial,
                optional::from_value_5(overflow),
                optional::from_value_5(Disambiguation::COMPATIBLE),
                optional::from_value_5(OffsetDisambiguation::REJECT),
                time_zone_provider(),
            );
            *t_2.p() = extract_rust_result_unique_ptr::<ZonedDateTime>(isolate, t.live());
            !Maybe::move_to_unique_ptr(t_2.live(), &raw mut zoned_relative_to)
        } {
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        just_2(
            &mut rt::scoped(RelativeTo::with_val_zoned_date_time(
                shared_ptr::<ZonedDateTime, *const ZonedDateTime>::from_unique_ptr(&raw mut zoned_relative_to),
            ))
            .0,
        )
    } else {
        // a. If value is not a String, throw a TypeError exception.
        if !instance_type::is_string(instance_type) {
            throw_new_error_3!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::Temporal,
                    Factory::new_string_from_static_chars(
                        Isolate::factory(isolate),
                        rt::literal(b"relativeTo must be object or string.\0"),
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
        let mut rust_result = rt::room!(result<OwnedRelativeTo, TemporalError>);
        {
            rt::temp!(t, function_5<__policy_func_72>);
            rt::temp!(t_2, function_5<__policy_func_73>);
            function_5::<__policy_func_72>::construct(
                t.p(),
                GetTemporalRelativeToOptionHandleUndefinedClosure { _empty: 0 },
            );
            handle_string_encodings(&raw mut rust_result, isolate, str_, t.live(), {
                function_5::<__policy_func_73>::construct(
                    t_2.p(),
                    GetTemporalRelativeToOptionHandleUndefinedClosure_2 { _empty: 0 },
                );
                t_2.live()
            });
        }
        let _rust_result = rt::guard(&raw mut rust_result);
        if !Maybe::move_to(
            &mut rt::scoped(extract_rust_result_owned_relative_to(isolate, &raw mut rust_result)).0,
            &raw mut relative_to,
        ) {
            return Maybe::from_null_maybe_type(NULL_MAYBE);
        }
        // 12. Return the Record { [[PlainRelativeTo]]: undefined,
        // [[ZonedRelativeTo]]: zonedRelativeTo }.
        just_2(&mut rt::scoped(RelativeTo::with_owned(&raw mut relative_to)).0)
    }
}
