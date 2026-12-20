// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::lib::__vector::vector::vector_DirectHandleUnchecked_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, DirectHandleVector, Handle};
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::Tagged_Object;

#[inline]
pub unsafe fn Is_String__Object(value: Handle<Object>) -> bool {
    crate::src::objects::casting::Is_String__Object(value.internal_op_deref_const_2e33d())
}

impl DirectHandleVector<Object> {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        vector_DirectHandleUnchecked_Object::empty(&raw const (*this).backing_)
    }

    #[inline]
    pub unsafe fn emplace_back_Tagged_Object_Isolate_ptr_ref(
        this: *mut Self,
        args: Tagged_Object,
        args_2: *mut Isolate,
    ) {
        vector_DirectHandleUnchecked_Object::__Cr_push_back_T_780bf(
            &raw mut (*this).backing_,
            DirectHandleUnchecked::<Object>::new_T(DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(args, args_2)),
        );
    }
}
