// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::internal_GeneratedCode_f6563;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

impl internal_GeneratedCode_f6563<i32, unsafe fn() -> i32> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_095f4(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_be08f(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_095f4(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn internal_Call_4eda5(this: *mut Self) -> i32 {
        rt::call_machine_code::<i32, ()>(rt::fn_address((*this).fn_ptr_), ())
    }
}
