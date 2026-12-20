// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/factory-inl.h

use crate::src::base::vector::StaticOneByteVector_11;
use crate::src::common::globals::AllocationType;
use crate::src::handles::handles::Handle_String_;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;

impl Factory {
    #[inline]
    pub unsafe fn NewStringFromStaticChars_11(
        this: *mut Self,
        str_: *const [i8; 11],
        allocation: AllocationType,
    ) -> Handle_String_ {
        FactoryBase_Factory::NewStringFromOneByte(
            this as *mut FactoryBase_Factory,
            StaticOneByteVector_11(str_),
            allocation,
        )
        .ToHandleChecked()
    }
}
