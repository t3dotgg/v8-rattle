// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/trigger-failure-extension.cc, src/extensions/trigger-failure-extension.h

use crate::imports::strcmp;
use crate::include::v8_data::Data;
use crate::include::v8_extension::Extension;
use crate::include::v8_fast_api_calls::CFunction;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::side_effect_type;
use crate::include::v8_primitive::{String_, String__Utf8Value};
use crate::include::v8_template::{FunctionTemplate, Signature, constructor_behavior};
use crate::include::v8_value::Value;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};

pub static TriggerFailureExtension_kSource: rt::Const<*const i8> = rt::Const::new(c"native function triggerCheckFalse();native function triggerAssertFalse();native function triggerSlowAssertFalse();".as_ptr());

impl TriggerFailureExtension {
    pub unsafe fn GetNativeFunctionTemplate(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String_>,
    ) -> Local<FunctionTemplate> {
        if {
            rt::temp!(t_1, String__Utf8Value);
            String__Utf8Value::ctor(t_1.p(), isolate, Local::<Value>::new_T_373::<String_>(str_));
            strcmp(String__Utf8Value::op_deref(t_1.live()), c"triggerCheckFalse".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::TriggerCheckFalse),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        } else if {
            rt::temp!(t_2, String__Utf8Value);
            String__Utf8Value::ctor(t_2.p(), isolate, Local::<Value>::new_T_373::<String_>(str_));
            strcmp(String__Utf8Value::op_deref(t_2.live()), c"triggerAssertFalse".as_ptr()) == 0
        } {
            FunctionTemplate::New(
                isolate,
                Some(Self::TriggerAssertFalse),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        } else {
            let _cmp: bool = {
                rt::temp!(t_3, String__Utf8Value);
                String__Utf8Value::ctor(t_3.p(), isolate, Local::<Value>::new_T_373::<String_>(str_));
                base_CmpEQImpl_T_T_424_52daf(
                    0,
                    strcmp(String__Utf8Value::op_deref(t_3.live()), c"triggerSlowAssertFalse".as_ptr()),
                )
            };
            rt::check!(
                _cmp,
                V8_Fatal,
                c"0 == strcmp(*v8::String::Utf8Value(isolate, str), \"triggerSlowAssertFalse\")"
            );
            FunctionTemplate::New(
                isolate,
                Some(Self::TriggerSlowAssertFalse),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        }
    }

    pub unsafe fn TriggerCheckFalse(info: *const FunctionCallbackInfo<Value>) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }

    pub unsafe fn TriggerAssertFalse(info: *const FunctionCallbackInfo<Value>) {}

    pub unsafe fn TriggerSlowAssertFalse(info: *const FunctionCallbackInfo<Value>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerFailureExtension {
    pub base: Extension,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerFailureExtension_vtable {
    pub destroy: unsafe fn(*mut TriggerFailureExtension),
    pub delete: unsafe fn(*mut TriggerFailureExtension),
    pub GetNativeFunctionTemplate:
        unsafe fn(*mut TriggerFailureExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

pub static TriggerFailureExtension_VTABLE: rt::Const<(rt::VTable<TriggerFailureExtension_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TriggerFailureExtension_vtable {
            destroy: TriggerFailureExtension::dtor,
            delete: |p0| unsafe {
                TriggerFailureExtension::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            GetNativeFunctionTemplate: |p0, p1, p2| unsafe {
                TriggerFailureExtension::GetNativeFunctionTemplate(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

impl TriggerFailureExtension {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Extension::dtor(this as *mut Extension); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Extension::ctor(
            this as *mut Extension,
            c"v8/trigger-failure".as_ptr(),
            *TriggerFailureExtension_kSource.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = &raw const TriggerFailureExtension_VTABLE.0.0.slots as *const rt::Table;
    }
}
