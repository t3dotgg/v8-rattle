// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/hashmap.h

use crate::src::base::hashmap::{
    DefaultAllocationPolicy, PointerTemplateHashMapImpl,
    TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
};

/// Hashmap<void*, void*> which compares the key pointers directly.
impl rt::Destroy
    for PointerTemplateHashMapImpl<
        DefaultAllocationPolicy,
        TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut PointerTemplateHashMapImpl<
            DefaultAllocationPolicy,
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        >,
    ) {
        PointerTemplateHashMapImpl::<
            DefaultAllocationPolicy,
            TemplateHashMapImplImplVoidPtrKeyEqualityMatcherDefaultAllocationPolicy,
        >::destroy(this)
    }
}
