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
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate, Signature};
use crate::include::v8_value::Value;
use crate::src::base::lazy_instance::Construct;
use crate::src::base::logging::{check, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::cmp_eq_impl_i32;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerFailureExtension {
    pub base: Extension,
}

impl TriggerFailureExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TriggerFailureExtensionVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Extension::destroy(this as *mut Extension); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TriggerFailureExtension as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TriggerFailureExtension {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Extension::construct(
            this as *mut Extension,
            c"v8/trigger-failure".as_ptr(),
            *TRIGGER_FAILURE_EXTENSION_SOURCE.p(),
            0,
            std::ptr::null_mut::<*const i8>(),
            -1,
        );
        (*this).base.vptr = rt::table!(TRIGGER_FAILURE_EXTENSION_VTABLE);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerFailureExtensionVtable {
    pub destroy: unsafe fn(*mut TriggerFailureExtension),
    pub delete: unsafe fn(*mut TriggerFailureExtension),
    pub get_native_function_template:
        unsafe fn(*mut TriggerFailureExtension, *mut Isolate, usize) -> Local<FunctionTemplate>,
}

#[cfg(not(feature = "libv8.so"))]
pub static TRIGGER_FAILURE_EXTENSION_VTABLE: rt::Const<(rt::VTable<TriggerFailureExtensionVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TriggerFailureExtensionVtable {
            destroy: TriggerFailureExtension::destroy,
            delete: |p0| unsafe {
                TriggerFailureExtension::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                TriggerFailureExtension::get_native_function_template(p0, p1, rt::same_bytes(p2))
            },
        },
    },));

rt::forward!(TriggerFailureExtension as Construct: construct(this: *mut Self) = Self::construct);

pub static TRIGGER_FAILURE_EXTENSION_SOURCE: rt::Const<*const i8> = rt::Const::new(c"native function triggerCheckFalse();native function triggerAssertFalse();native function triggerSlowAssertFalse();".as_ptr());

impl TriggerFailureExtension {
    #[cfg(not(feature = "libv8.so"))]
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
                Some(Self::trigger_check_false),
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
                Some(Self::trigger_assert_false),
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
                Some(Self::trigger_slow_assert_false),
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

    pub unsafe fn trigger_check_false(info: *const FunctionCallbackInfo<Value>) {
        check!(false, c"false");
    }

    pub unsafe fn trigger_assert_false(info: *const FunctionCallbackInfo<Value>) {}

    pub unsafe fn trigger_slow_assert_false(info: *const FunctionCallbackInfo<Value>) {}
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/trigger_failure_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
