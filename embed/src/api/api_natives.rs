// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/api/api-natives.cc, src/api/api-natives.h
// What libv8.so has in another form than src/api/api_natives.rs, or alone.

use super::*;

impl ApiNatives {
    /// A convenient internal wrapper around FunctionTemplate::New() for creating
    /// getter/setter callback function templates.
    pub unsafe fn create_accessor_function_template_info(
        i_isolate: Ptr<Isolate>,
        callback: Option<unsafe extern "C" fn(*const FunctionCallbackInfo<Value>)>,
        length: i32,
        side_effect_type: SideEffectType,
    ) -> DirectHandle<FunctionTemplateInfo> {
        // TODO(v8:5962): move function_template_new() from api.cc here.
        let isolate = i_isolate.cast::<v8_isolate::Isolate>();
        let func_template = FunctionTemplate::make(
            isolate,
            callback,
            Local::<Data>::from_local_value(Local::new()),
            Local::new(),
            length,
            ConstructorBehavior::Throw,
            side_effect_type,
            Ptr::null(),
            0,
            0,
            0,
        );
        Utils::open_direct_handle_function_template(func_template.deref())
    }
}
