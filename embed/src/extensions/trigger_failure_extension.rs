// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/trigger-failure-extension.cc, src/extensions/trigger-failure-extension.h
// What libv8.so has in another form than src/extensions/trigger_failure_extension.rs, or alone.

use super::*;

impl TriggerFailureExtension {
    pub unsafe extern "C" fn trigger_check_false_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_check_false(Ptr::new(p0))
    }

    pub unsafe extern "C" fn trigger_assert_false_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_assert_false(Ptr::new(p0))
    }

    pub unsafe extern "C" fn trigger_slow_assert_false_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_slow_assert_false(Ptr::new(p0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerFailureExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut TriggerFailureExtension),
    pub delete: unsafe extern "C" fn(*mut TriggerFailureExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut TriggerFailureExtension, *mut Isolate, u64) -> u64,
}

unsafe extern "C" fn trigger_failure_extension_vtable_destroy(p0: *mut TriggerFailureExtension) { (*p0).destroy() }

unsafe extern "C" fn trigger_failure_extension_vtable_delete(p0: *mut TriggerFailureExtension) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn trigger_failure_extension_vtable_get_native_function_template(
    p0: *mut TriggerFailureExtension,
    p1: *mut Isolate,
    p2: u64,
) -> u64 {
    rt::same_bytes((*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2)))
}

pub static TRIGGER_FAILURE_EXTENSION_VTABLE: rt::Const<(rt::VTable<TriggerFailureExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TriggerFailureExtensionVtable {
            destroy: trigger_failure_extension_vtable_destroy,
            delete: trigger_failure_extension_vtable_delete,
            get_native_function_template: trigger_failure_extension_vtable_get_native_function_template,
        },
    },));

impl TriggerFailureExtension {
    pub unsafe fn get_native_function_template(
        &self,
        isolate: Ptr<Isolate>,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        if {
            rt::object!(t = Utf8Value::construct(isolate, Local::from_local(str_)));
            strcmp((*t).deref_mut().raw(), c"triggerCheckFalse".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::trigger_check_false_c),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
        } else if {
            rt::object!(t = Utf8Value::construct(isolate, Local::from_local(str_)));
            strcmp((*t).deref_mut().raw(), c"triggerAssertFalse".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::trigger_assert_false_c),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
        } else {
            let _cmp: bool = {
                rt::temp!(t, Utf8Value);
                t.p().construct(isolate, Local::from_local(str_));
                0 == strcmp((*t.live()).deref_mut().raw(), c"triggerSlowAssertFalse".as_ptr())
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"0 == strcmp(*v8::String::Utf8Value(isolate, str), \"triggerSlowAssertFalse\")"
            );
            FunctionTemplate::make(
                isolate,
                Some(Self::trigger_slow_assert_false_c),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
        }
    }
}
