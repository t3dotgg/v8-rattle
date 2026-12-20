// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/trigger-failure-extension.cc, src/extensions/trigger-failure-extension.h
// What libv8.so has in another form than src/extensions/trigger_failure_extension.rs, or alone.

use super::*;
use crate::src::copies::base::logging::cmp_eq_impl_i32;

impl TriggerFailureExtension {
    pub unsafe extern "C" fn trigger_check_false_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_check_false(p0)
    }

    pub unsafe extern "C" fn trigger_assert_false_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_assert_false(p0)
    }

    pub unsafe extern "C" fn trigger_slow_assert_false_c(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_slow_assert_false(p0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerFailureExtensionVtable {
    pub destroy: unsafe extern "C" fn(*mut TriggerFailureExtension),
    pub delete: unsafe extern "C" fn(*mut TriggerFailureExtension),
    pub get_native_function_template: unsafe extern "C" fn(*mut TriggerFailureExtension, *mut Isolate, usize) -> usize,
}

unsafe extern "C" fn trigger_failure_extension_vtable_destroy(p0: *mut TriggerFailureExtension) {
    TriggerFailureExtension::destroy(p0)
}

unsafe extern "C" fn trigger_failure_extension_vtable_delete(p0: *mut TriggerFailureExtension) {
    TriggerFailureExtension::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn trigger_failure_extension_vtable_get_native_function_template(
    p0: *mut TriggerFailureExtension,
    p1: *mut Isolate,
    p2: usize,
) -> usize {
    rt::same_bytes(TriggerFailureExtension::get_native_function_template(p0, p1, rt::same_bytes(p2)))
}

pub static TRIGGER_FAILURE_EXTENSION_VTABLE: rt::Const<(rt::VTable<TriggerFailureExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TriggerFailureExtensionVtable {
            destroy: trigger_failure_extension_vtable_destroy,
            delete: trigger_failure_extension_vtable_delete,
            get_native_function_template: trigger_failure_extension_vtable_get_native_function_template,
        },
    },));

impl TriggerFailureExtension {
    pub unsafe fn get_native_function_template(
        this: *mut Self,
        isolate: *mut Isolate,
        str_: Local<String>,
    ) -> Local<FunctionTemplate> {
        if {
            rt::temp!(t, Utf8Value);
            Utf8Value::construct(t.p(), isolate, Local::<Value>::from_local(str_));
            strcmp(Utf8Value::deref_mut(t.live()), c"triggerCheckFalse".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::trigger_check_false_c),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        } else if {
            rt::temp!(t, Utf8Value);
            Utf8Value::construct(t.p(), isolate, Local::<Value>::from_local(str_));
            strcmp(Utf8Value::deref_mut(t.live()), c"triggerAssertFalse".as_ptr()) == 0
        } {
            FunctionTemplate::make(
                isolate,
                Some(Self::trigger_assert_false_c),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        } else {
            let _cmp: bool = {
                rt::temp!(t, Utf8Value);
                Utf8Value::construct(t.p(), isolate, Local::<Value>::from_local(str_));
                cmp_eq_impl_i32(0, strcmp(Utf8Value::deref_mut(t.live()), c"triggerSlowAssertFalse".as_ptr()))
            };
            rt::check!(
                _cmp,
                v8_fatal,
                c"0 == strcmp(*v8::String::Utf8Value(isolate, str), \"triggerSlowAssertFalse\")"
            );
            FunctionTemplate::make(
                isolate,
                Some(Self::trigger_slow_assert_false_c),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )
        }
    }
}
