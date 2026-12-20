// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::src::execution::isolate::Isolate;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::Tagged_Code;

// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> i32>,
}

impl GeneratedCode_i32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i32 { rt::call_machine_code::<i32, ()>(rt::fn_address((*this).fn_ptr_), ()) }
}
