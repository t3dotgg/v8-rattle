// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_internal::Internals;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_primitive::String;
use crate::src::api::api::clear_weak;
use crate::test_::cctest::copies::test_api::WeakCallbackDataType;
use rt::{Place as _, Ptr, Text as _};

impl PersistentBase<String> {
    #[inline(always)]
    pub unsafe fn ne(&self, that: Ptr<Self>) -> bool { !self.eq(that) }
}

impl PersistentBase<Object> {
    #[inline(always)]
    pub unsafe fn clear_weak_weak_callback_data_type(&self) -> Ptr<WeakCallbackDataType> {
        clear_weak(*self.slot_mut()).cast()
    }

    /// Returns the class ID previously assigned to this handle or 0 if no class ID
    /// was previously assigned.
    #[inline(always)]
    pub unsafe fn wrapper_class_id(&self) -> u16 {
        if self.is_empty() {
            return 0;
        }
        let addr = (*self.slot()).cast::<u8>().offset(Internals::NODE_CLASS_ID_OFFSET as isize);
        *addr.cast::<u16>()
    }
}
