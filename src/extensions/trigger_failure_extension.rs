// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/extensions/trigger-failure-extension.cc, src/extensions/trigger-failure-extension.h

use std::ptr;
use crate::imports::strcmp;
use crate::include::v8_extension::Extension;
use crate::include::v8_function_callback::FunctionCallbackInfo;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::SideEffectType;
use crate::include::v8_primitive::{String, Utf8Value};
use crate::include::v8_template::{ConstructorBehavior, FunctionTemplate};
use crate::include::v8_value::Value;
use crate::src::base::logging::{check, v8_fatal};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TriggerFailureExtension {
    pub base: Extension,
}

rt::derives!(TriggerFailureExtension, base: Extension);

impl TriggerFailureExtension {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TriggerFailureExtensionVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Extension::destroy(self); }

    #[inline]
    pub unsafe fn construct(&self) {
        Extension::construct(
            self,
            c"v8/trigger-failure".p(),
            *TRIGGER_FAILURE_EXTENSION_SOURCE.p(),
            0,
            Ptr::null(),
            -1,
        );
        self.m().vptr = Ptr::new(rt::table!(TRIGGER_FAILURE_EXTENSION_VTABLE));
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trigger_check_false_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_check_false(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trigger_assert_false_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_assert_false(Ptr::new(p0))
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn trigger_slow_assert_false_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::trigger_slow_assert_false(Ptr::new(p0))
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
        type_info: ptr::null(),
        slots: TriggerFailureExtensionVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            get_native_function_template: |p0, p1, p2| unsafe {
                (*p0).get_native_function_template(Ptr::new(p1), rt::same_bytes(p2))
            },
        },
    },));

pub static TRIGGER_FAILURE_EXTENSION_SOURCE: rt::Const<Ptr<i8>> = rt::Const::new(Ptr::new(c"native function triggerCheckFalse();native function triggerAssertFalse();native function triggerSlowAssertFalse();".as_ptr()));

impl TriggerFailureExtension {
    #[cfg(not(feature = "libv8.so"))]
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
                Some(Self::trigger_check_false_plain),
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
                Some(Self::trigger_assert_false_plain),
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
                Some(Self::trigger_slow_assert_false_plain),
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

    pub unsafe fn trigger_check_false(info: Ptr<FunctionCallbackInfo<Value>>) {
        check!(false, c"false");
    }

    // DCHECK(false);
    pub unsafe fn trigger_assert_false(info: Ptr<FunctionCallbackInfo<Value>>) {}

    pub unsafe fn trigger_slow_assert_false(info: Ptr<FunctionCallbackInfo<Value>>) {}
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/extensions/trigger_failure_extension.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
