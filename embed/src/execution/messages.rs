// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/messages.cc, src/execution/messages.h
// What libv8.so has in another form than src/execution/messages.rs, or alone.

use super::*;
use crate::src::api::api::to_c_data_message_listener_tag;

impl MessageHandler {
    pub unsafe fn report_message_no_exceptions(
        isolate: Ptr<Isolate>,
        loc: Ptr<MessageLocation>,
        message: DirectHandle<Object, Handle<Object>>,
        api_exception_obj: Local<Value>,
    ) {
        let api_message_obj = Utils::message_to_local_object(message);
        let error_level = api_message_obj.error_level();
        let global_listeners = <DirectHandle<ArrayList>>::from_handle(isolate.factory().message_listeners());
        let global_length = *Ptr::to(&mut global_listeners.ulength()).value_move();
        if global_length == 0 {
            Self::default_message_report(isolate, loc, message);
        } else {
            for i in 0..global_length {
                let _scope = rt::scoped(HandleScope::new(isolate));
                if is_undefined_object(global_listeners.get(i)) {
                    continue;
                }
                let listener = cast::<FixedArray, Object, _, Tagged<FixedArray>>(global_listeners.get(i));
                let callback_obj = cast::<Foreign, Object, _, Tagged<Foreign>>(listener.get(0));
                let message_levels = Smi::to_int(listener.get(2));
                if (message_levels & error_level) == 0 {
                    continue;
                }
                let callback =
                    to_c_data_message_listener_tag(isolate, TaggedObject::from_tagged_impl(callback_obj.base.base));
                let callback_data =
                    DirectHandle::<Object, Handle<Object>>::with_object_object(listener.get(1), isolate);
                // Do not allow exceptions to propagate.
                rt::object!(try_catch = TryCatch::construct(isolate.cast()));
                rt::known(callback)(
                    rt::same_bytes(api_message_obj),
                    rt::same_bytes::<Local<Value>, u64>(if is_undefined_object(callback_data.deref_object()) {
                        api_exception_obj
                    } else {
                        Utils::to_local_object(callback_data)
                    }),
                );
            }
        }
    }
}
