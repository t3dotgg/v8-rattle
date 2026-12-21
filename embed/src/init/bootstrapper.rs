// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/bootstrapper.cc, src/init/bootstrapper.h
// What libv8.so has in another form than src/init/bootstrapper.rs, or alone.

use super::*;

pub unsafe extern "C" fn lazy_initialize_date_to_temporal_instant_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_date_to_temporal_instant(rt::same_bytes(p0), Ptr::new(p1))
}

pub unsafe extern "C" fn lazy_initialize_global_this_temporal_c(p0: u64, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_global_this_temporal(rt::same_bytes(p0), Ptr::new(p1))
}

impl Genesis {
    pub unsafe fn initialize_global_harmony_temporal(&self) {
        if !V8_FLAGS.harmony_temporal.to_value() {
            return;
        }
        // The Temporal object is set up lazily upon first access.
        let global = <DirectHandle<JSGlobalObject>>::with_object(self.native_context().global_object(), self.isolate());
        let name =
            <DirectHandle<String>>::from_handle(self.factory().internalize_utf8_string(string_view::of(c"Temporal")));
        let accessor = Accessors::make_accessor(
            self.isolate(),
            DirectHandle::from_direct_handle(name),
            Some(lazy_initialize_global_this_temporal_c),
            None,
        );
        accessor.set_replace_on_access(true);
        JSObject::set_accessor(
            DirectHandle::from_direct_handle_js_global_object(global),
            DirectHandle::from_direct_handle(name),
            accessor,
            DONT_ENUM,
        )
        .check();
        // Likewise Date.toTemporalInstant.
        let date_func = <DirectHandle<JSFunction>>::with_object(self.native_context().date_function(), self.isolate());
        let date_prototype = <DirectHandle<JSObject>>::with_object(
            cast::<JSObject, JSReceiver, _, Tagged<JSObject>>(date_func.instance_prototype()),
            self.isolate(),
        );
        let name = <DirectHandle<String>>::from_handle(
            self.factory().internalize_utf8_string(string_view::of(c"toTemporalInstant")),
        );
        let accessor = Accessors::make_accessor(
            self.isolate(),
            DirectHandle::from_direct_handle(name),
            Some(lazy_initialize_date_to_temporal_instant_c),
            None,
        );
        accessor.set_replace_on_access(true);
        JSObject::set_accessor(date_prototype, DirectHandle::from_direct_handle(name), accessor, DONT_ENUM).check();
    }
}
