// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::Internals;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_primitive::String;
use crate::src::api::api::clear_weak;
use crate::test_::cctest::test_api::WeakCallbackDataType;

impl PersistentBase<String> {
    #[inline(always)]
    pub unsafe fn ne(this: *const Self, that: *const Self) -> bool { !Self::eq(this, that) }
}

impl PersistentBase<Object> {
    #[inline(always)]
    pub unsafe fn clear_weak_weak_callback_data_type(this: *mut Self) -> *mut WeakCallbackDataType {
        clear_weak(*IndirectHandleBase::slot_mut(this as *mut IndirectHandleBase)) as *mut WeakCallbackDataType
    }

    /// *
    /// Returns the class ID previously assigned to this handle or 0 if no class ID
    /// was previously assigned.
    #[inline(always)]
    pub unsafe fn wrapper_class_id(this: *const Self) -> u16 {
        if (*this).base.is_empty() {
            return 0;
        }
        let addr = (*IndirectHandleBase::slot(this as *const IndirectHandleBase) as *mut u8)
            .offset(Internals::NODE_CLASS_ID_OFFSET as isize);
        *(addr as *mut u16)
    }
}
