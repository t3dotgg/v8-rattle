// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::lib::map::CcTestMapType;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl, StaticallyAllocatedInstanceTrait, ThreadSafeInitOnceTrait,
};

impl LazyInstanceImpl<CcTestMapType, DefaultConstructTrait<CcTestMapType>> {
    #[inline]
    pub unsafe fn init_instance(storage: *mut rt::c_void) {
        StaticallyAllocatedInstanceTrait::<CcTestMapType>::init_storage_using_trait::<
            24,
            DefaultConstructTrait<CcTestMapType>,
        >(storage as *mut [i8; 24]);
    }

    #[inline]
    pub unsafe fn init(this: *const Self) {
        ThreadSafeInitOnceTrait::init(
            &raw mut (*(this as *mut Self)).once,
            Some(Self::init_instance),
            &raw mut (*(this as *mut Self)).storage as *mut rt::c_void,
        );
    }

    #[inline]
    pub unsafe fn get(this: *const Self) -> *const CcTestMapType {
        Self::init(this);
        StaticallyAllocatedInstanceTrait::<CcTestMapType>::mutable_instance::<24>(
            &raw mut (*(this as *mut Self)).storage as *mut [i8; 24],
        )
    }
}
