// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::lib::__atomic::atomic::atomic_u8;
use crate::src::base::lazy_instance::ThreadSafeInitOnceTrait;
use crate::test_::cctest::copies::lib::map::map_string_CcTest_ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_map_string_CcTest_ptr {
    pub _empty: u8,
}

impl StaticallyAllocatedInstanceTrait_map_string_CcTest_ptr {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 24]) -> *mut map_string_CcTest_ptr {
        storage as *mut map_string_CcTest_ptr
    }

    #[inline]
    pub unsafe fn InitStorageUsingTrait_adaa(storage: *mut [i8; 24]) {
        DefaultConstructTrait_map_string_CcTest_ptr::Construct(storage as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_map_string_CcTest_ptr {
    pub _empty: u8,
}

impl DefaultConstructTrait_map_string_CcTest_ptr {
    // Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut map_string_CcTest_ptr;
        map_string_CcTest_ptr::ctor(p_1);
        p_1;
    }
}

// TODO(pliard): Handle instances destruction (using global destructors).
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyInstanceImpl_e29e {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 24],
}

impl LazyInstanceImpl_e29e {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_map_string_CcTest_ptr::InitStorageUsingTrait_adaa(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn Init(this: *const Self) {
        ThreadSafeInitOnceTrait::Init_fn_void_ptr(
            &raw mut (*(this as *mut Self)).once_,
            Some(Self::InitInstance),
            &raw mut (*(this as *mut Self)).storage_ as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn Pointer(this: *mut Self) -> *mut map_string_CcTest_ptr {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_map_string_CcTest_ptr::MutableInstance(&raw mut (*this).storage_)
    }

    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const map_string_CcTest_ptr {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_map_string_CcTest_ptr::MutableInstance(
            &raw mut (*(this as *mut Self)).storage_,
        )
    }
}
