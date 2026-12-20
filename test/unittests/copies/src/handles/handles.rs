// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h, src/handles/handles.h

use crate::lib::__vector::vector::vector_DirectHandleUnchecked_JSObject;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked, DirectHandleVector, Handle, HandleBase};
use crate::src::heap::local_heap::LocalHeap;
use crate::src::objects::casting::internal_Is_T_202_af04b;
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::Tagged_Smi;
use crate::src::objects::trusted_object::TrustedObject;

#[inline]
pub unsafe fn Is_TrustedByteArray_TrustedObject(value: Handle<TrustedObject>) -> bool {
    internal_Is_T_202_af04b::<TrustedObject>(value.internal_op_deref_const_a21ff())
}

impl Handle<Smi> {
    #[inline(always)]
    pub unsafe fn new_Tagged_Smi_LocalHeap_ptr(object: Tagged_Smi, local_heap: *mut LocalHeap) -> Self {
        Self { base: HandleBase::new_usize_LocalHeap_ptr(object.base.ptr(), local_heap), _of: std::marker::PhantomData }
    }
}

#[inline(always)]
pub unsafe fn handle_Smi(object: Tagged_Smi, local_heap: *mut LocalHeap) -> Handle<Smi> {
    Handle::<Smi>::new_Tagged_Smi_LocalHeap_ptr(object, local_heap)
}

#[inline]
pub unsafe fn Is_TrustedByteArray_TrustedObject_DirectHandle_TrustedObject(value: DirectHandle<TrustedObject>) -> bool {
    internal_Is_T_202_af04b::<TrustedObject>(value.internal_op_deref_const_6bcd5())
}

impl DirectHandle<String_> {
    #[inline(always)]
    pub unsafe fn equals(self, other: Self) -> bool { self.handle_.equals(other.handle_) }
}

impl DirectHandleVector<JSObject> {
    #[inline]
    pub unsafe fn emplace_back_Handle_JSObject_ref(this: *mut Self, args: Handle<JSObject>) {
        vector_DirectHandleUnchecked_JSObject::__Cr_push_back_T_780bf(
            &raw mut (*this).backing_,
            DirectHandleUnchecked::<JSObject>::new_T(DirectHandle::<JSObject>::internal_new_T_674_f08ef(args)),
        );
    }
}
