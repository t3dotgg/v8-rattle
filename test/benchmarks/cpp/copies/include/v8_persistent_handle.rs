// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_ObjectTemplate;
use crate::include::v8_persistent_handle::{Global_ObjectTemplate, PersistentBase_ObjectTemplate, PersistentBase_Value};
use crate::include::v8_weak_callback_info::WeakCallbackType;
use crate::src::api::api::{MakeWeak_usize_ptr, MoveGlobalReference};
use crate::test_::benchmarks::cpp::bindings::UnmanagedWrappableBase;
use crate::test_::benchmarks::cpp::copies::include::v8_weak_callback_info::WeakCallbackInfo_UnmanagedWrappableBase;

impl Global_ObjectTemplate {
    // *
    // Construct a Global from a Local with automatic up casting.
    // When the Local is non-empty, a new storage cell is created
    // pointing to the same object, and no flags are set.
    #[inline(always)]
    pub unsafe fn new_ObjectTemplate(isolate: *mut Isolate, that: Local_ObjectTemplate) -> Self {
        Self {
            base: PersistentBase_ObjectTemplate::new_usize_ptr(PersistentBase_ObjectTemplate::New(
                isolate,
                IndirectHandleBase::value_ObjectTemplate_0(&raw const that.base.base),
            )),
        }
    }
}

impl PersistentBase_Value {
    #[inline(always)]
    pub unsafe fn SetWeak_UnmanagedWrappableBase(
        this: *mut Self,
        parameter: *mut UnmanagedWrappableBase,
        callback: Option<unsafe fn(*const WeakCallbackInfo_UnmanagedWrappableBase)>,
        type_: WeakCallbackType,
    ) {
        MakeWeak_usize_ptr(
            *IndirectHandleBase::slot(this as *mut IndirectHandleBase),
            parameter as *mut rt::c_void,
            rt::bit_cast(callback),
            type_,
        );
    }
}

impl Global_ObjectTemplate {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase_ObjectTemplate) =
            PersistentBase_ObjectTemplate::new_usize_ptr(*IndirectHandleBase::slot(&raw mut (*other).base.base));
        if !(*other).base.base.IsEmpty() {
            MoveGlobalReference(
                IndirectHandleBase::slot(&raw mut (*other).base.base),
                IndirectHandleBase::slot(&raw mut (*this).base.base),
            );
            IndirectHandleBase::Clear(&raw mut (*other).base.base);
        }
    }
}
