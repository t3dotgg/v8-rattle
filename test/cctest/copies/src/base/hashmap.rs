// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use crate::src::base::hashmap::{
    DefaultAllocationPolicy, PointerTemplateHashMapImpl, TemplateHashMapImpl_void_ptr_9936_Impl,
};

/// Hashmap<void*, void*> which compares the key pointers directly.
impl rt::Destroy for PointerTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut PointerTemplateHashMapImpl<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>,
    ) {
        PointerTemplateHashMapImpl::<DefaultAllocationPolicy, TemplateHashMapImpl_void_ptr_9936_Impl>::dtor(this)
    }
}
