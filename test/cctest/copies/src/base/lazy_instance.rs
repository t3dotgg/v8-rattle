// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::lib::map::map_string_CcTest_ptr;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl_e29e, StaticallyAllocatedInstanceTrait, ThreadSafeInitOnceTrait,
};

impl StaticallyAllocatedInstanceTrait<map_string_CcTest_ptr> {
    #[inline]
    pub unsafe fn InitStorageUsingTrait_adaa(storage: *mut [i8; 24]) {
        DefaultConstructTrait::<map_string_CcTest_ptr>::base_Construct_void_ptr_8280c(storage as *mut rt::c_void);
    }
}

impl DefaultConstructTrait<map_string_CcTest_ptr> {
    /// Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn base_Construct_void_ptr_8280c(allocated_ptr: *mut rt::c_void) {
        map_string_CcTest_ptr::ctor(allocated_ptr as *mut map_string_CcTest_ptr);
    }
}

impl LazyInstanceImpl_e29e {
    #[inline]
    pub unsafe fn base_InitInstance_void_ptr_74ebd(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<map_string_CcTest_ptr>::InitStorageUsingTrait_adaa(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn base_Init_const_2ab7a(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::base_InitInstance_void_ptr_74ebd),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn base_Pointer_06aa0(this: *mut Self) -> *mut map_string_CcTest_ptr {
        Self::base_Init_const_2ab7a(this);
        StaticallyAllocatedInstanceTrait::<map_string_CcTest_ptr>::MutableInstance::<24>(
            &raw mut (*this).storage_ as *mut [i8; 24],
        )
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const map_string_CcTest_ptr {
        Self::base_Init_const_2ab7a(this);
        StaticallyAllocatedInstanceTrait::<map_string_CcTest_ptr>::MutableInstance::<24>(
            &raw mut (*(this as *mut Self)).storage_ as *mut [i8; 24],
        )
    }
}
