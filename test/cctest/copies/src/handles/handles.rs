// Copyright 2006-2008 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/handles/handles-inl.h

use crate::src::handles::handles::Handle;
use crate::src::objects::casting::internal_Is_T_202_e82f9;
use crate::src::objects::objects::Object;
use crate::src::objects::union::JSAny;

#[inline]
pub unsafe fn Is_Smi_Object(value: Handle<Object>) -> bool {
    crate::src::objects::casting::Is_Smi_Object(value.internal_op_deref_const_2e33d())
}

#[inline]
pub unsafe fn Is_Smi_JSAny(value: Handle<JSAny>) -> bool {
    internal_Is_T_202_e82f9::<JSAny>(value.internal_op_deref_const_fd519())
}
