// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::include::v8_internal::KB;
use crate::src::base::platform::platform::Stack;
use crate::src::base::vector::{VectorOf_u8, Vector_u8};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::Tagged_Code;
use crate::src::sandbox::hardware_support::EnterSandboxScope;
use crate::src::utils::utils::GetCurrentStackPosition;

// The stack limit beyond which we will throw stack overflow errors in
// generated code. Because generated code uses the C stack, we just use
// the C stack limit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimulatorStack {
    pub _empty: u8,
}

impl SimulatorStack {
    #[inline]
    pub unsafe fn JsLimitFromCLimit(isolate: *mut Isolate, c_limit: usize) -> usize { c_limit }

    #[inline]
    pub unsafe fn GetCentralStackView(isolate: *mut Isolate) -> Vector_u8 {
        let upper_bound: usize = Stack::GetStackStart().to_usize();
        let size: usize = Isolate::stack_size(isolate).wrapping_add(Self::JSStackLimitMargin() as usize);
        let lower_bound: usize = upper_bound.wrapping_sub(size);
        VectorOf_u8(lower_bound as *mut u8, size)
    }

    #[inline]
    pub unsafe fn JSStackLimitMargin() -> i32 { 40 * KB }

    // Returns the current stack address on the native stack frame.
    // The returned address is comparable with JS stack address.
    #[inline]
    pub unsafe fn RegisterJSStackComparableAddress(isolate: *mut Isolate) -> usize { GetCurrentStackPosition() }
}

// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_usize_i32_e601 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize, i32, *const u8, *const u8, *mut i32, i32, i32, *mut Isolate, usize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize_u32_usize_usize_usize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32, usize, usize, usize) -> usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize_usize_6ec8 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize, usize, usize, usize, isize, *mut *mut usize) -> usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize_usize_MicrotaskQueue_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize, *mut MicrotaskQueue) -> usize>,
}

impl GeneratedCode_i32_usize_i32_e601 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_usize_u32_usize_usize_usize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_usize_usize_6ec8 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_usize_usize_MicrotaskQueue_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_usize_i32_e601 {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: usize,
        args_2: i32,
        args_3: *const u8,
        args_4: *const u8,
        args_5: *mut i32,
        args_6: i32,
        args_7: i32,
        args_8: *mut Isolate,
        args_9: usize,
    ) -> i32 {
        rt::call_machine_code::<i32, (usize, i32, *const u8, *const u8, *mut i32, i32, i32, *mut Isolate, usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9),
        )
    }
}

impl GeneratedCode_usize_u32_usize_usize_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32, args_2: usize, args_3: usize, args_4: usize) -> usize {
        rt::call_machine_code::<usize, (u32, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_usize_usize_6ec8 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: usize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
        args_5: isize,
        args_6: *mut *mut usize,
    ) -> usize {
        rt::call_machine_code::<usize, (usize, usize, usize, usize, isize, *mut *mut usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6),
        )
    }
}

impl GeneratedCode_usize_usize_MicrotaskQueue_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: usize, args_2: *mut MicrotaskQueue) -> usize {
        rt::call_machine_code::<usize, (usize, *mut MicrotaskQueue)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_usize_i32_e601 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: usize,
        args_2: i32,
        args_3: *const u8,
        args_4: *const u8,
        args_5: *mut i32,
        args_6: i32,
        args_7: i32,
        args_8: *mut Isolate,
        args_9: usize,
    ) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl GeneratedCode_usize_u32_usize_usize_usize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32, args_2: usize, args_3: usize, args_4: usize) -> usize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, fn_ptr: Option<unsafe fn(u32, usize, usize, usize) -> usize>) -> Self {
        Self { isolate_: isolate, fn_ptr_: fn_ptr }
    }
}

impl GeneratedCode_usize_usize_6ec8 {
    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        fn_ptr: Option<unsafe fn(usize, usize, usize, usize, isize, *mut *mut usize) -> usize>,
    ) -> Self {
        Self { isolate_: isolate, fn_ptr_: fn_ptr }
    }
}

impl GeneratedCode_usize_usize_MicrotaskQueue_ptr {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, fn_ptr: Option<unsafe fn(usize, *mut MicrotaskQueue) -> usize>) -> Self {
        Self { isolate_: isolate, fn_ptr_: fn_ptr }
    }
}

// Allow to use {GeneratedCode<ret(arg1, arg2)>} instead of
// {GeneratedCode<ret, arg1, arg2>}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_fn_1f2c0 {
    pub base: GeneratedCode_usize_u32_usize_usize_usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_fn_3beab {
    pub base: GeneratedCode_usize_usize_6ec8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_fn_4ca68 {
    pub base: GeneratedCode_usize_usize_MicrotaskQueue_ptr,
}

impl internal_GeneratedCode_fn_1f2c0 {
    // Automatically convert from {GeneratedCode<ret, arg1, arg2>} to
    // {GeneratedCode<ret(arg1, arg2)>}.
    #[inline]
    pub unsafe fn new(other: GeneratedCode_usize_u32_usize_usize_usize) -> Self {
        Self { base: GeneratedCode_usize_u32_usize_usize_usize::new(other.isolate_, other.fn_ptr_) }
    }
}

impl internal_GeneratedCode_fn_3beab {
    #[inline]
    pub unsafe fn new(other: GeneratedCode_usize_usize_6ec8) -> Self {
        Self { base: GeneratedCode_usize_usize_6ec8::new(other.isolate_, other.fn_ptr_) }
    }
}

impl internal_GeneratedCode_fn_4ca68 {
    #[inline]
    pub unsafe fn new(other: GeneratedCode_usize_usize_MicrotaskQueue_ptr) -> Self {
        Self { base: GeneratedCode_usize_usize_MicrotaskQueue_ptr::new(other.isolate_, other.fn_ptr_) }
    }
}
