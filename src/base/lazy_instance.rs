// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::lib::__atomic::atomic::atomic_u8;
use crate::src::base::once::CallOnce_void_ptr;
use crate::src::base::platform::mutex::Mutex;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticallyAllocatedInstanceTrait_Mutex {
    pub _empty: u8,
}

impl StaticallyAllocatedInstanceTrait_Mutex {
    #[inline]
    pub unsafe fn MutableInstance(storage: *mut [i8; 8]) -> *mut Mutex { storage as *mut Mutex }

    #[inline]
    pub unsafe fn InitStorageUsingTrait_DefaultConstructTrait_Mutex(storage: *mut [i8; 8]) {
        DefaultConstructTrait_Mutex::Construct(storage as *mut rt::c_void);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultConstructTrait_Mutex {
    pub _empty: u8,
}

impl DefaultConstructTrait_Mutex {
    // Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn Construct(allocated_ptr: *mut rt::c_void) {
        let p_1 = allocated_ptr as *mut Mutex;
        Mutex::ctor(p_1);
        p_1;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadSafeInitOnceTrait {
    pub _empty: u8,
}

impl ThreadSafeInitOnceTrait {
    #[inline]
    pub unsafe fn Init_fn_void_ptr(
        once: *mut atomic_u8,
        function: Option<unsafe fn(*mut rt::c_void)>,
        storage: *mut rt::c_void,
    ) {
        CallOnce_void_ptr(once, function, storage);
    }
}

// TODO(pliard): Handle instances destruction (using global destructors).
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LazyMutex {
    pub once_: atomic_u8,
    pub pad_1: [u8; 7],
    pub storage_: [i8; 8],
}

impl LazyMutex {
    #[inline]
    pub unsafe fn InitInstance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait_Mutex::InitStorageUsingTrait_DefaultConstructTrait_Mutex(
            storage as *mut [i8; 8],
        );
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
    pub unsafe fn Pointer(this: *mut Self) -> *mut Mutex {
        Self::Init(this);
        StaticallyAllocatedInstanceTrait_Mutex::MutableInstance(&raw mut (*this).storage_)
    }
}

// LeakyObject<T> wraps an object of type T, which is initialized in the
// constructor but never destructed. Thus LeakyObject<T> is trivially
// destructible and can be used in static (lazily initialized) variables.
#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct LeakyObject_RandomNumberGenerator {
    pub storage_: [i8; 24],
}

impl LeakyObject_RandomNumberGenerator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        let p_1 = &raw mut (*this).storage_ as *mut RandomNumberGenerator;
        RandomNumberGenerator::ctor(p_1);
        p_1;
    }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut RandomNumberGenerator {
        &raw mut (*this).storage_ as *mut RandomNumberGenerator
    }
}
