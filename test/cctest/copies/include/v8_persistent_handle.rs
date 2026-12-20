// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-persistent-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::Internals;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::PersistentBase;
use crate::include::v8_primitive::String_;
use crate::src::api::api::ClearWeak;
use crate::test_::cctest::test_api::PhantomStdMapTraits_i32_Object_WeakCallbackDataType;

impl PersistentBase<String_> {
    #[inline(always)]
    pub unsafe fn op_ne_String_(this: *const Self, that: *const Self) -> bool { !Self::op_eq(this, that) }
}

impl PersistentBase<Object> {
    #[inline(always)]
    pub unsafe fn ClearWeak_WeakCallbackDataType(
        this: *mut Self,
    ) -> *mut PhantomStdMapTraits_i32_Object_WeakCallbackDataType {
        ClearWeak(*IndirectHandleBase::slot(this as *mut IndirectHandleBase))
            as *mut PhantomStdMapTraits_i32_Object_WeakCallbackDataType
    }

    /// *
    /// Returns the class ID previously assigned to this handle or 0 if no class ID
    /// was previously assigned.
    #[inline(always)]
    pub unsafe fn WrapperClassId(this: *const Self) -> u16 {
        if (*this).base.IsEmpty() {
            return 0;
        }
        let addr = (*IndirectHandleBase::slot_const(this as *const IndirectHandleBase) as *mut u8)
            .offset(Internals::kNodeClassIdOffset as isize);
        *(addr as *mut u16)
    }
}
