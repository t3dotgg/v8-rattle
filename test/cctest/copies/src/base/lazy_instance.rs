// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/lazy-instance.h

use crate::lib::map::CcTestMapType;
use crate::src::base::lazy_instance::{
    DefaultConstructTrait, LazyInstanceImpl, StaticallyAllocatedInstanceTrait, ThreadSafeInitOnceTrait,
};
use rt::{Place as _, Ptr, Text as _};

impl DefaultConstructTrait<CcTestMapType> {
    /// Constructs the provided object which was already allocated.
    #[inline]
    pub unsafe fn construct_cc_test_map_type(allocated_ptr: Ptr<rt::c_void>) {
        allocated_ptr.cast::<CcTestMapType>().construct();
    }
}

impl LazyInstanceImpl<CcTestMapType, DefaultConstructTrait<CcTestMapType>> {
    pub unsafe fn init_instance_plain(p0: *mut rt::c_void) { Self::init_instance::<24>(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn init(&self) {
        ThreadSafeInitOnceTrait::init(self.once.p(), Some(Self::init_instance_plain), self.storage.p().cast());
    }

    #[inline]
    pub unsafe fn get(&self) -> Ptr<CcTestMapType> {
        self.init();
        StaticallyAllocatedInstanceTrait::<CcTestMapType>::mutable_instance::<24>(self.storage.p().cast())
    }
}
