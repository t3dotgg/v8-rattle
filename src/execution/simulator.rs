// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::include::v8_internal::KB;
use crate::src::base::platform::platform::Stack;
use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_02473};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::utils::utils::GetCurrentStackPosition;

// Running without a simulator on a native platform.

/// The stack limit beyond which we will throw stack overflow errors in
/// generated code. Because generated code uses the C stack, we just use
/// the C stack limit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimulatorStack {
    pub _empty: u8,
}

impl SimulatorStack {
    #[inline]
    pub unsafe fn JsLimitFromCLimit(isolate: *mut Isolate, c_limit: usize) -> usize { c_limit }

    #[inline]
    pub unsafe fn GetCentralStackView(isolate: *mut Isolate) -> base_Vector_02473<u8> {
        let upper_bound = Stack::GetStackStart().to_usize();
        let size = Isolate::stack_size(isolate).wrapping_add(Self::JSStackLimitMargin() as usize);
        let lower_bound = upper_bound.wrapping_sub(size);
        base_VectorOf_T_usize_249_a1b3f::<u8>(lower_bound as *mut u8, size)
    }

    #[inline]
    pub unsafe fn JSStackLimitMargin() -> i32 { 40 * KB }

    /// Returns the current stack address on the native stack frame.
    /// The returned address is comparable with JS stack address.
    #[inline]
    pub unsafe fn RegisterJSStackComparableAddress(isolate: *mut Isolate) -> usize { GetCurrentStackPosition() }
}

/// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
/// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_a7f35<Return, Args0, Args1, T> {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0, Args1)>,
}

pub type GeneratedCode_bool_i32_ptr_i32_ptr =
    internal_GeneratedCode_a7f35<bool, *mut i32, *mut i32, unsafe fn(*mut i32, *mut i32) -> bool>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_9ab7b<Return, Args0, Args9> {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args9) -> Return>,
}

pub type GeneratedCode_f64_f64_f64_f64_3298 = internal_GeneratedCode_9ab7b<f64, f64, isize>;

pub type GeneratedCode_f64_f64_f64 = internal_GeneratedCode_a7f35<f64, f64, f64, unsafe fn(f64, f64) -> f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_5aa81<Return, Args0, T> {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0)>,
}

pub type GeneratedCode_f64_f64 = internal_GeneratedCode_5aa81<f64, f64, unsafe fn(f64) -> f64>;

pub type GeneratedCode_f64_isize_isize_8731 = internal_GeneratedCode_9ab7b<f64, isize, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_f6563<Return, T> {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<T>,
    pub _of: std::marker::PhantomData<Return>,
}

pub type GeneratedCode_f32_f32_f32 = internal_GeneratedCode_a7f35<f32, f32, f32, unsafe fn(f32, f32) -> f32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_613ef<Return, Args0, Args1, Args2, T> {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0, Args1, Args2)>,
}

pub type GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr =
    internal_GeneratedCode_613ef<i32, *mut f64, *mut f64, *mut f64, unsafe fn(*mut f64, *mut f64, *mut f64) -> i32>;

pub type GeneratedCode_i32_f64_ptr_f64_ptr =
    internal_GeneratedCode_a7f35<i32, *mut f64, *mut f64, unsafe fn(*mut f64, *mut f64) -> i32>;

pub type GeneratedCode_i32_f64_ptr_u16_ptr =
    internal_GeneratedCode_a7f35<i32, *mut f64, *mut u16, unsafe fn(*mut f64, *mut u16) -> i32>;

pub type GeneratedCode_i32_f64_f64_f64 =
    internal_GeneratedCode_613ef<i32, f64, f64, f64, unsafe fn(f64, f64, f64) -> i32>;

pub type GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr =
    internal_GeneratedCode_613ef<i32, *mut f32, *mut f32, *mut f32, unsafe fn(*mut f32, *mut f32, *mut f32) -> i32>;

pub type GeneratedCode_i32_f32_ptr_f32_ptr =
    internal_GeneratedCode_a7f35<i32, *mut f32, *mut f32, unsafe fn(*mut f32, *mut f32) -> i32>;

pub type GeneratedCode_i32_f32_ptr_i32_ptr =
    internal_GeneratedCode_a7f35<i32, *mut f32, *mut i32, unsafe fn(*mut f32, *mut i32) -> i32>;

pub type GeneratedCode_i32_f32_f32_f32 =
    internal_GeneratedCode_613ef<i32, f32, f32, f32, unsafe fn(f32, f32, f32) -> i32>;

pub type GeneratedCode_i32_f32_f32 = internal_GeneratedCode_a7f35<i32, f32, f32, unsafe fn(f32, f32) -> i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_15f93<Return, Args0, Args1, Args2, Args3, T> {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0, Args1, Args2, Args3)>,
}

pub type GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr = internal_GeneratedCode_15f93<
    i32,
    i32,
    *mut i32,
    *mut i32,
    *mut i32,
    unsafe fn(i32, *mut i32, *mut i32, *mut i32) -> i32,
>;

pub type GeneratedCode_i32_i32_i32_i32 =
    internal_GeneratedCode_613ef<i32, i32, i32, i32, unsafe fn(i32, i32, i32) -> i32>;

pub type GeneratedCode_i32_i32_i32_u32 =
    internal_GeneratedCode_613ef<i32, i32, i32, u32, unsafe fn(i32, i32, u32) -> i32>;

pub type GeneratedCode_i32_i32_i32 = internal_GeneratedCode_a7f35<i32, i32, i32, unsafe fn(i32, i32) -> i32>;

pub type GeneratedCode_i32_i32_u32_i32 =
    internal_GeneratedCode_613ef<i32, i32, u32, i32, unsafe fn(i32, u32, i32) -> i32>;

pub type GeneratedCode_i32_i32_u32_u32 =
    internal_GeneratedCode_613ef<i32, i32, u32, u32, unsafe fn(i32, u32, u32) -> i32>;

pub type GeneratedCode_i32_i32 = internal_GeneratedCode_5aa81<i32, i32, unsafe fn(i32) -> i32>;

pub type GeneratedCode_i32_isize_ptr_isize_ptr =
    internal_GeneratedCode_a7f35<i32, *mut isize, *mut isize, unsafe fn(*mut isize, *mut isize) -> i32>;

pub type GeneratedCode_i32_isize_4703 = internal_GeneratedCode_15f93<
    i32,
    isize,
    *mut isize,
    *mut isize,
    *mut isize,
    unsafe fn(isize, *mut isize, *mut isize, *mut isize) -> i32,
>;

pub type GeneratedCode_i32_isize_isize =
    internal_GeneratedCode_a7f35<i32, isize, isize, unsafe fn(isize, isize) -> i32>;

pub type GeneratedCode_i32_isize = internal_GeneratedCode_5aa81<i32, isize, unsafe fn(isize) -> i32>;

pub type GeneratedCode_i32_i16_ptr_i32_ptr =
    internal_GeneratedCode_a7f35<i32, *mut i16, *mut i32, unsafe fn(*mut i16, *mut i32) -> i32>;

pub type GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr = internal_GeneratedCode_15f93<
    i32,
    i16,
    *mut i16,
    *mut i16,
    *mut i16,
    unsafe fn(i16, *mut i16, *mut i16, *mut i16) -> i32,
>;

pub type GeneratedCode_i32_i8_ptr_i16_ptr =
    internal_GeneratedCode_a7f35<i32, *mut i8, *mut i16, unsafe fn(*mut i8, *mut i16) -> i32>;

pub type GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr =
    internal_GeneratedCode_613ef<i32, *mut i8, *mut i8, *mut i16, unsafe fn(*mut i8, *mut i8, *mut i16) -> i32>;

pub type GeneratedCode_i32_i8_ptr_i8_ptr =
    internal_GeneratedCode_a7f35<i32, *mut i8, *mut i8, unsafe fn(*mut i8, *mut i8) -> i32>;

pub type GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr =
    internal_GeneratedCode_15f93<i32, i8, *mut i8, *mut i8, *mut i8, unsafe fn(i8, *mut i8, *mut i8, *mut i8) -> i32>;

pub type GeneratedCode_i32_u8_ptr_u16_ptr =
    internal_GeneratedCode_a7f35<i32, *mut u8, *mut u16, unsafe fn(*mut u8, *mut u16) -> i32>;

pub type GeneratedCode_i32_u32_i32_u32 =
    internal_GeneratedCode_613ef<i32, u32, i32, u32, unsafe fn(u32, i32, u32) -> i32>;

pub type GeneratedCode_i32_u32_u32_u32 =
    internal_GeneratedCode_613ef<i32, u32, u32, u32, unsafe fn(u32, u32, u32) -> i32>;

pub type GeneratedCode_i32_u32_u32 = internal_GeneratedCode_a7f35<i32, u32, u32, unsafe fn(u32, u32) -> i32>;

pub type GeneratedCode_i32_u32 = internal_GeneratedCode_5aa81<i32, u32, unsafe fn(u32) -> i32>;

pub type GeneratedCode_i32_usize_ptr_d7e2 = internal_GeneratedCode_15f93<
    i32,
    *mut usize,
    *mut usize,
    *mut usize,
    *mut usize,
    unsafe fn(*mut usize, *mut usize, *mut usize, *mut usize) -> i32,
>;

pub type GeneratedCode_i32_usize_ptr_37c0 = internal_GeneratedCode_613ef<
    i32,
    *mut usize,
    *mut usize,
    *mut usize,
    unsafe fn(*mut usize, *mut usize, *mut usize) -> i32,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_usize_i32_e601 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize, i32, *const u8, *const u8, *mut i32, i32, i32, *mut Isolate, usize) -> i32>,
}

pub type GeneratedCode_i32_usize = internal_GeneratedCode_5aa81<i32, usize, unsafe fn(usize) -> i32>;

pub type GeneratedCode_i32_u16_ptr_i16_ptr =
    internal_GeneratedCode_a7f35<i32, *mut u16, *mut i16, unsafe fn(*mut u16, *mut i16) -> i32>;

pub type GeneratedCode_i32_u16_ptr_u32_ptr =
    internal_GeneratedCode_a7f35<i32, *mut u16, *mut u32, unsafe fn(*mut u16, *mut u32) -> i32>;

pub type GeneratedCode_i32_u16_ptr_u16_ptr =
    internal_GeneratedCode_a7f35<i32, *mut u16, *mut u16, unsafe fn(*mut u16, *mut u16) -> i32>;

pub type GeneratedCode_i32_void_ptr_void_ptr_i32 = internal_GeneratedCode_613ef<
    i32,
    *mut rt::c_void,
    *mut rt::c_void,
    i32,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, i32) -> i32,
>;

pub type GeneratedCode_i32_void_ptr_3196 = internal_GeneratedCode_15f93<
    i32,
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32,
>;

pub type GeneratedCode_i32_void_ptr_void_ptr_void_ptr = internal_GeneratedCode_613ef<
    i32,
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32,
>;

pub type GeneratedCode_i32_void_ptr_void_ptr = internal_GeneratedCode_a7f35<
    i32,
    *mut rt::c_void,
    *mut rt::c_void,
    unsafe fn(*mut rt::c_void, *mut rt::c_void) -> i32,
>;

pub type GeneratedCode_i32_void_ptr =
    internal_GeneratedCode_5aa81<i32, *mut rt::c_void, unsafe fn(*mut rt::c_void) -> i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_cd4db<Args0, Args1, Args10, Args11> {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<
        unsafe fn(
            Args0,
            Args1,
            Args0,
            Args1,
            Args0,
            Args1,
            Args0,
            Args1,
            Args0,
            Args1,
            Args10,
            Args11,
            Args10,
            Args11,
            Args10,
            Args11,
            Args10,
            Args11,
            Args10,
            Args11,
        ) -> isize,
    >,
}

pub type GeneratedCode_isize_f64_f64_83b9 = internal_GeneratedCode_cd4db<f64, f64, f64, f64>;

pub type GeneratedCode_isize_f64_f64_eb14 = internal_GeneratedCode_cd4db<f64, f64, isize, isize>;

pub type GeneratedCode_isize_f64_f64_0eb3 = internal_GeneratedCode_9ab7b<isize, f64, f64>;

pub type GeneratedCode_isize_f64_isize_e13c = internal_GeneratedCode_cd4db<f64, isize, f64, isize>;

pub type GeneratedCode_isize_isize_f64_a5f0 = internal_GeneratedCode_cd4db<isize, f64, isize, f64>;

pub type GeneratedCode_isize_isize_f64_isize =
    internal_GeneratedCode_613ef<isize, isize, f64, isize, unsafe fn(isize, f64, isize) -> isize>;

pub type GeneratedCode_isize_isize_a07f = internal_GeneratedCode_cd4db<isize, isize, f64, f64>;

pub type GeneratedCode_isize_isize_c73c = internal_GeneratedCode_cd4db<isize, isize, isize, isize>;

pub type GeneratedCode_isize_isize_bd22 = internal_GeneratedCode_9ab7b<isize, isize, isize>;

pub type GeneratedCode_isize_isize_isize =
    internal_GeneratedCode_a7f35<isize, isize, isize, unsafe fn(isize, isize) -> isize>;

pub type GeneratedCode_isize_isize = internal_GeneratedCode_5aa81<isize, isize, unsafe fn(isize) -> isize>;

pub type GeneratedCode_u32_f64_f64_f64_f64 =
    internal_GeneratedCode_15f93<u32, f64, f64, f64, f64, unsafe fn(f64, f64, f64, f64) -> u32>;

pub type GeneratedCode_u32_f64 = internal_GeneratedCode_5aa81<u32, f64, unsafe fn(f64) -> u32>;

pub type GeneratedCode_u32_f32_f32_f32_f32 =
    internal_GeneratedCode_15f93<u32, f32, f32, f32, f32, unsafe fn(f32, f32, f32, f32) -> u32>;

pub type GeneratedCode_u32_u32_u32_f32_f64 =
    internal_GeneratedCode_15f93<u32, u32, u32, f32, f64, unsafe fn(u32, u32, f32, f64) -> u32>;

pub type GeneratedCode_u32_u32_u32_u32_u32 =
    internal_GeneratedCode_15f93<u32, u32, u32, u32, u32, unsafe fn(u32, u32, u32, u32) -> u32>;

pub type GeneratedCode_u32_u32_u32_u32 =
    internal_GeneratedCode_613ef<u32, u32, u32, u32, unsafe fn(u32, u32, u32) -> u32>;

pub type GeneratedCode_u32_u32 = internal_GeneratedCode_5aa81<u32, u32, unsafe fn(u32) -> u32>;

pub type GeneratedCode_u32_usize_usize_usize_usize =
    internal_GeneratedCode_15f93<u32, usize, usize, usize, usize, unsafe fn(usize, usize, usize, usize) -> u32>;

pub type GeneratedCode_usize_i32 = internal_GeneratedCode_5aa81<usize, i32, unsafe fn(i32) -> usize>;

pub type GeneratedCode_usize_u32_usize_usize_usize =
    internal_GeneratedCode_15f93<usize, u32, usize, usize, usize, unsafe fn(u32, usize, usize, usize) -> usize>;

pub type GeneratedCode_usize_usize_ptr_usize_ptr =
    internal_GeneratedCode_a7f35<usize, *mut usize, *mut usize, unsafe fn(*mut usize, *mut usize) -> usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize_usize_6ec8 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize, usize, usize, usize, isize, *mut *mut usize) -> usize>,
}

pub type GeneratedCode_usize_usize_MicrotaskQueue_ptr =
    internal_GeneratedCode_a7f35<usize, usize, *mut MicrotaskQueue, unsafe fn(usize, *mut MicrotaskQueue) -> usize>;

pub type GeneratedCode_usize_usize = internal_GeneratedCode_5aa81<usize, usize, unsafe fn(usize) -> usize>;

pub type GeneratedCode_u16_u16_ptr = internal_GeneratedCode_5aa81<u16, *mut u16, unsafe fn(*mut u16) -> u16>;

pub type GeneratedCode_void_const_u32_ptr_u32_ptr =
    internal_GeneratedCode_a7f35<(), *const u32, *mut u32, unsafe fn(*const u32, *mut u32)>;

pub type GeneratedCode_void_i32 = internal_GeneratedCode_5aa81<(), i32, unsafe fn(i32)>;

pub type GeneratedCode_void_void_ptr_8696 = internal_GeneratedCode_15f93<
    (),
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void),
>;

pub type GeneratedCode_void_void_ptr_void_ptr_void_ptr = internal_GeneratedCode_613ef<
    (),
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void),
>;

pub type GeneratedCode_void_void_ptr_void_ptr =
    internal_GeneratedCode_a7f35<(), *mut rt::c_void, *mut rt::c_void, unsafe fn(*mut rt::c_void, *mut rt::c_void)>;

pub type GeneratedCode_void_void_ptr = internal_GeneratedCode_5aa81<(), *mut rt::c_void, unsafe fn(*mut rt::c_void)>;

impl GeneratedCode_i32_usize_i32_e601 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: internal_Tagged_c3d49<Code, Tagged_HeapObject>) -> Self {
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
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl GeneratedCode_usize_u32_usize_usize_usize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_37f2c(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u32_usize_usize_usize(
        this: *mut Self,
        args: u32,
        args_2: usize,
        args_3: usize,
        args_4: usize,
    ) -> usize {
        rt::call_machine_code::<usize, (u32, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_u32_usize_usize_usize(
        this: *mut Self,
        args: u32,
        args_2: usize,
        args_3: usize,
        args_4: usize,
    ) -> usize {
        Self::Call_u32_usize_usize_usize(this, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, fn_ptr: Option<unsafe fn(u32, usize, usize, usize) -> usize>) -> Self {
        Self { isolate_: isolate, fn_ptr_: fn_ptr, _of: std::marker::PhantomData }
    }
}

impl GeneratedCode_usize_usize_6ec8 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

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
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_edf49(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_usize(this: *mut Self, args: usize, args_2: *mut MicrotaskQueue) -> usize {
        rt::call_machine_code::<usize, (usize, *mut MicrotaskQueue)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, fn_ptr: Option<unsafe fn(usize, *mut MicrotaskQueue) -> usize>) -> Self {
        Self { isolate_: isolate, fn_ptr_: fn_ptr, _of: std::marker::PhantomData }
    }
}

/// Allow to use {GeneratedCode<ret(arg1, arg2)>} instead of
/// {GeneratedCode<ret, arg1, arg2>}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_GeneratedCode_1d149<T> {
    pub base: T,
}

impl internal_GeneratedCode_1d149<GeneratedCode_usize_u32_usize_usize_usize> {
    /// Automatically convert from {GeneratedCode<ret, arg1, arg2>} to
    /// {GeneratedCode<ret(arg1, arg2)>}.
    #[inline]
    pub unsafe fn new_GeneratedCode_usize_u32_usize_usize_usize(
        other: GeneratedCode_usize_u32_usize_usize_usize,
    ) -> Self {
        Self { base: GeneratedCode_usize_u32_usize_usize_usize::new(other.isolate_, other.fn_ptr_) }
    }
}

impl internal_GeneratedCode_1d149<GeneratedCode_usize_usize_6ec8> {
    #[inline]
    pub unsafe fn new(other: GeneratedCode_usize_usize_6ec8) -> Self {
        Self { base: GeneratedCode_usize_usize_6ec8::new(other.isolate_, other.fn_ptr_) }
    }
}

impl internal_GeneratedCode_1d149<GeneratedCode_usize_usize_MicrotaskQueue_ptr> {
    #[inline]
    pub unsafe fn new_GeneratedCode_usize_usize_MicrotaskQueue_ptr(
        other: GeneratedCode_usize_usize_MicrotaskQueue_ptr,
    ) -> Self {
        Self { base: GeneratedCode_usize_usize_MicrotaskQueue_ptr::new(other.isolate_, other.fn_ptr_) }
    }
}
