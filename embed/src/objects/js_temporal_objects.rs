// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-temporal-objects-inl.h, src/objects/js-temporal-objects.cc, src/objects/js-temporal-objects.h
// What libv8.so has in another form than src/objects/js_temporal_objects.rs, or alone.

use super::*;
use crate::include::v8_platform::PlatformVtable;

/// https://tc39.es/proposal-temporal/#sec-temporal-systemutcepochnanoseconds
pub unsafe fn system_utc_epoch_nanoseconds(isolate: *mut Isolate) -> I128Nanoseconds {
    let context = DirectHandle::<NativeContext>::from_handle(Isolate::native_context(isolate));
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
