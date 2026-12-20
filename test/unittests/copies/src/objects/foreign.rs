// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/foreign-inl.h

use crate::src::objects::foreign::Foreign;
use crate::src::objects::heap_object::HeapObject;
use crate::src::sandbox::external_pointer::ExternalPointerMember_77_95;
use crate::src::sandbox::isolate::IsolateForSandbox;

impl Foreign {
    #[inline]
    pub unsafe fn init_foreign_address_77(this: *mut Self, isolate: IsolateForSandbox, initial_value: usize) {
        ExternalPointerMember_77_95::Init_77(
            &raw mut (*this).foreign_address_,
            HeapObject::address(this as *const HeapObject),
            isolate,
            initial_value,
        );
    }
}
