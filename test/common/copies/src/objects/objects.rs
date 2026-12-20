// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/objects-inl.h

use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_object::is_string;
use crate::src::objects::objects::Object;
use crate::src::objects::string::String;
use crate::src::objects::union::UnionHeapNumberBigInt;

impl Object {
    /// ES6 section 7.1.12 ToString
    #[inline]
    pub unsafe fn to_string_js_any_direct_handle(
        isolate: *mut Isolate,
        input: DirectHandle<UnionHeapNumberBigInt>,
    ) -> MaybeDirectHandle<String> {
        if is_string(input.deref_3().base) {
            return MaybeDirectHandle::from_direct_handle(cast::<
                DirectHandle<UnionHeapNumberBigInt>,
                DirectHandle<String>,
                String,
                UnionHeapNumberBigInt,
            >(input));
        }
        Self::convert_to_string_direct_handle(
            isolate,
            cast::<DirectHandle<UnionHeapNumberBigInt>, DirectHandle<Self>, Self, UnionHeapNumberBigInt>(input),
        )
    }
}
