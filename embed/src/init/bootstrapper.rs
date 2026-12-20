// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/init/bootstrapper.cc, src/init/bootstrapper.h
// What libv8.so has in another form than src/init/bootstrapper.rs, or alone.

use super::*;

pub unsafe extern "C" fn lazy_initialize_date_to_temporal_instant_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_date_to_temporal_instant(rt::same_bytes(p0), p1)
}

pub unsafe extern "C" fn lazy_initialize_global_this_temporal_c(p0: usize, p1: *const PropertyCallbackInfo<Value>) {
    lazy_initialize_global_this_temporal(rt::same_bytes(p0), p1)
}

impl Genesis {
    pub unsafe fn initialize_global_harmony_temporal(this: *mut Self) {
        if !V8_FLAGS.harmony_temporal.to_bool() {
            return;
        }
        // The Temporal object is set up lazily upon first access.
        let global = DirectHandle::<JSGlobalObject>::with_object(
            NativeContext::global_object(Self::native_context(this).arrow().arrow().arrow()),
            Self::isolate(this),
        );
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Self::factory(this),
            string_view::of(c"Temporal"),
        ));
        let accessor = Accessors::make_accessor(
            Self::isolate(this),
            DirectHandle::<Name>::from_direct_handle(name),
            Some(lazy_initialize_global_this_temporal_c),
            None,
        );
        AccessorInfo::set_replace_on_access(accessor.arrow().arrow().arrow(), true);
        JSObject::set_accessor(
            DirectHandle::<JSObject>::from_direct_handle_js_global_object(global),
            DirectHandle::<Name>::from_direct_handle(name),
            accessor,
            DONT_ENUM,
        )
        .check();
        // Likewise Date.toTemporalInstant.
        let date_func = DirectHandle::<JSFunction>::with_object(
            Context::date_function(Self::native_context(this).arrow().arrow().arrow() as *const Context),
            Self::isolate(this),
        );
        let date_prototype = DirectHandle::<JSObject>::with_object(
            cast::<Tagged<JSReceiver>, Tagged<JSObject>, JSObject, JSReceiver>(JSFunction::instance_prototype(
                date_func.arrow().arrow().arrow(),
            )),
            Self::isolate(this),
        );
        let name = DirectHandle::<String>::from_handle(Factory::internalize_utf8_string(
            Self::factory(this),
            string_view::of(c"toTemporalInstant"),
        ));
        let accessor = Accessors::make_accessor(
            Self::isolate(this),
            DirectHandle::<Name>::from_direct_handle(name),
            Some(lazy_initialize_date_to_temporal_instant_c),
            None,
        );
        AccessorInfo::set_replace_on_access(accessor.arrow().arrow().arrow(), true);
        JSObject::set_accessor(date_prototype, DirectHandle::<Name>::from_direct_handle(name), accessor, DONT_ENUM)
            .check();
    }
}
