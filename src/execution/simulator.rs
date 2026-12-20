// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::include::v8_internal::KB;
use crate::src::base::platform::platform::Stack;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::Tagged;
use crate::src::utils::utils::get_current_stack_position;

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
    pub unsafe fn js_limit_from_c_limit(isolate: *mut Isolate, c_limit: usize) -> usize { c_limit }

    #[inline]
    pub unsafe fn get_central_stack_view(isolate: *mut Isolate) -> Vector<u8> {
        let upper_bound = Stack::get_stack_start().to_usize();
        let size = Isolate::stack_size(isolate).wrapping_add(Self::js_stack_limit_margin() as usize);
        let lower_bound = upper_bound.wrapping_sub(size);
        vector_of_with_size::<*mut u8, Vector<u8>>(lower_bound as *mut u8, size)
    }

    #[inline]
    pub unsafe fn js_stack_limit_margin() -> i32 { 40 * KB }

    /// Returns the current stack address on the native stack frame.
    /// The returned address is comparable with JS stack address.
    #[inline]
    pub unsafe fn register_js_stack_comparable_address(isolate: *mut Isolate) -> usize { get_current_stack_position() }
}

/// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
/// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode<Return, Args0, Args1, T = unsafe fn(Args0, Args0) -> Return> {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0, Args1)>,
}

pub type GeneratedCodeI32Ptr = GeneratedCode<bool, *mut i32, *mut i32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_6<Return, Args0, Args9> {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<unsafe fn(Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args9) -> Return>,
}

pub type GeneratedCodeF64F64F64 = GeneratedCode_6<f64, f64, isize>;

pub type GeneratedCodeF64F64F64_2 = GeneratedCode<f64, f64, f64, unsafe fn(f64, f64) -> f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_4<Return, Args0, T = unsafe fn(Args0) -> Return> {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0)>,
}

pub type GeneratedCodeF64F64 = GeneratedCode_4<f64, f64, unsafe fn(f64) -> f64>;

pub type GeneratedCodeIsizeIsizeF64 = GeneratedCode_6<f64, isize, f64>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_3<Return, T = unsafe fn() -> Return> {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<T>,
    pub _of: std::marker::PhantomData<Return>,
}

pub type GeneratedCodeF32F32 = GeneratedCode<f32, f32, f32, unsafe fn(f32, f32) -> f32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_2<Return, Args0, Args1, Args2, T = unsafe fn(Args0, Args0, Args0) -> Return> {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0, Args1, Args2)>,
}

pub type GeneratedCodeF64PtrF64F64 = GeneratedCode_2<i32, *mut f64, *mut f64, *mut f64>;

pub type GeneratedCodeF64PtrF64 = GeneratedCode<i32, *mut f64, *mut f64>;

pub type GeneratedCodeF64PtrU16 = GeneratedCode<i32, *mut f64, *mut u16, unsafe fn(*mut f64, *mut u16) -> i32>;

pub type GeneratedCodeF64I32 = GeneratedCode_2<i32, f64, f64, f64>;

pub type GeneratedCodeF32PtrF32F32 = GeneratedCode_2<i32, *mut f32, *mut f32, *mut f32>;

pub type GeneratedCodeF32PtrF32 = GeneratedCode<i32, *mut f32, *mut f32>;

pub type GeneratedCodeF32PtrI32 = GeneratedCode<i32, *mut f32, *mut i32, unsafe fn(*mut f32, *mut i32) -> i32>;

pub type GeneratedCodeF32I32F32 = GeneratedCode_2<i32, f32, f32, f32>;

pub type GeneratedCodeF32I32 = GeneratedCode<i32, f32, f32>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_5<Return, Args0, Args1, Args2, Args3, T = unsafe fn(Args0, Args0, Args0, Args0) -> Return> {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<T>,
    pub _of: std::marker::PhantomData<(Return, Args0, Args1, Args2, Args3)>,
}

pub type GeneratedCodeI32I32Ptr =
    GeneratedCode_5<i32, i32, *mut i32, *mut i32, *mut i32, unsafe fn(i32, *mut i32, *mut i32, *mut i32) -> i32>;

pub type GeneratedCodeI32I32I32 = GeneratedCode_2<i32, i32, i32, i32, unsafe fn(i32, i32, i32) -> i32>;

pub type GeneratedCodeI32I32U32 = GeneratedCode_2<i32, i32, i32, u32, unsafe fn(i32, i32, u32) -> i32>;

pub type GeneratedCodeI32I32 = GeneratedCode<i32, i32, i32, unsafe fn(i32, i32) -> i32>;

pub type GeneratedCodeI32U32I32 = GeneratedCode_2<i32, i32, u32, i32, unsafe fn(i32, u32, i32) -> i32>;

pub type GeneratedCodeI32U32U32 = GeneratedCode_2<i32, i32, u32, u32, unsafe fn(i32, u32, u32) -> i32>;

pub type GeneratedCodeI32I32_2 = GeneratedCode_4<i32, i32, unsafe fn(i32) -> i32>;

pub type GeneratedCodeIsizePtr = GeneratedCode<i32, *mut isize, *mut isize>;

pub type GeneratedCodeIsizeIsizePtr = GeneratedCode_5<
    i32,
    isize,
    *mut isize,
    *mut isize,
    *mut isize,
    unsafe fn(isize, *mut isize, *mut isize, *mut isize) -> i32,
>;

pub type GeneratedCodeIsizeIsizeI32 = GeneratedCode<i32, isize, isize>;

pub type GeneratedCodeI16Ptr = GeneratedCode<i32, *mut i16, *mut i32, unsafe fn(*mut i16, *mut i32) -> i32>;

pub type GeneratedCodeI16 =
    GeneratedCode_5<i32, i16, *mut i16, *mut i16, *mut i16, unsafe fn(i16, *mut i16, *mut i16, *mut i16) -> i32>;

pub type GeneratedCodeI8PtrI16 = GeneratedCode<i32, *mut i8, *mut i16, unsafe fn(*mut i8, *mut i16) -> i32>;

pub type GeneratedCodeI8PtrI8I16 =
    GeneratedCode_2<i32, *mut i8, *mut i8, *mut i16, unsafe fn(*mut i8, *mut i8, *mut i16) -> i32>;

pub type GeneratedCodeI8PtrI8 = GeneratedCode<i32, *mut i8, *mut i8>;

pub type GeneratedCodeI8 =
    GeneratedCode_5<i32, i8, *mut i8, *mut i8, *mut i8, unsafe fn(i8, *mut i8, *mut i8, *mut i8) -> i32>;

pub type GeneratedCodeU8 = GeneratedCode<i32, *mut u8, *mut u16, unsafe fn(*mut u8, *mut u16) -> i32>;

pub type GeneratedCodeU32I32 = GeneratedCode_2<i32, u32, i32, u32, unsafe fn(u32, i32, u32) -> i32>;

pub type GeneratedCodeU32U32U32 = GeneratedCode_2<i32, u32, u32, u32>;

pub type GeneratedCodeU32U32 = GeneratedCode<i32, u32, u32>;

pub type GeneratedCodeUsizePtrI32Usize = GeneratedCode_5<i32, *mut usize, *mut usize, *mut usize, *mut usize>;

pub type GeneratedCodeUsizePtrI32 = GeneratedCode_2<i32, *mut usize, *mut usize, *mut usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCodeUsizeI32 {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<unsafe fn(usize, i32, *const u8, *const u8, *mut i32, i32, i32, *mut Isolate, usize) -> i32>,
}

pub type GeneratedCodeU16I16 = GeneratedCode<i32, *mut u16, *mut i16, unsafe fn(*mut u16, *mut i16) -> i32>;

pub type GeneratedCodeU16U32 = GeneratedCode<i32, *mut u16, *mut u32, unsafe fn(*mut u16, *mut u32) -> i32>;

pub type GeneratedCodeU16U16 = GeneratedCode<i32, *mut u16, *mut u16>;

pub type GeneratedCodeVoidI32 = GeneratedCode_2<
    i32,
    *mut rt::c_void,
    *mut rt::c_void,
    i32,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, i32) -> i32,
>;

pub type GeneratedCodeVoidVoidI32 =
    GeneratedCode_5<i32, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void>;

pub type GeneratedCodeVoidVoidI32_2 = GeneratedCode_2<i32, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void>;

pub type GeneratedCodeVoidI32_2 = GeneratedCode<i32, *mut rt::c_void, *mut rt::c_void>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCodeIsize<Args0, Args1, Args10, Args11> {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<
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

pub type GeneratedCodeF64IsizeF64 = GeneratedCodeIsize<f64, f64, f64, f64>;

pub type GeneratedCodeF64IsizeIsize = GeneratedCodeIsize<f64, f64, isize, isize>;

pub type GeneratedCodeF64Isize = GeneratedCode_6<isize, f64, f64>;

pub type GeneratedCodeF64IsizeF64_2 = GeneratedCodeIsize<f64, isize, f64, isize>;

pub type GeneratedCodeIsizeF64F64 = GeneratedCodeIsize<isize, f64, isize, f64>;

pub type GeneratedCodeIsizeF64 = GeneratedCode_2<isize, isize, f64, isize, unsafe fn(isize, f64, isize) -> isize>;

pub type GeneratedCodeIsizeIsizeIsize = GeneratedCodeIsize<isize, isize, f64, f64>;

pub type GeneratedCodeIsizeIsizeIsize_2 = GeneratedCodeIsize<isize, isize, isize, isize>;

pub type GeneratedCodeIsizeIsizeIsize_3 = GeneratedCode_6<isize, isize, isize>;

pub type GeneratedCodeIsizeIsizeIsize_4 = GeneratedCode<isize, isize, isize, unsafe fn(isize, isize) -> isize>;

pub type GeneratedCodeIsize_2 = GeneratedCode_4<isize, isize, unsafe fn(isize) -> isize>;

pub type GeneratedCodeF64U32 = GeneratedCode_5<u32, f64, f64, f64, f64>;

pub type GeneratedCodeF32U32 = GeneratedCode_5<u32, f32, f32, f32, f32>;

pub type GeneratedCodeU32U32F32 = GeneratedCode_5<u32, u32, u32, f32, f64, unsafe fn(u32, u32, f32, f64) -> u32>;

pub type GeneratedCodeU32U32U32_2 = GeneratedCode_5<u32, u32, u32, u32, u32, unsafe fn(u32, u32, u32, u32) -> u32>;

pub type GeneratedCodeU32U32U32_3 = GeneratedCode_2<u32, u32, u32, u32, unsafe fn(u32, u32, u32) -> u32>;

pub type GeneratedCodeU32 = GeneratedCode_4<u32, u32, unsafe fn(u32) -> u32>;

pub type GeneratedCodeUsizeUsizeU32 = GeneratedCode_5<u32, usize, usize, usize, usize>;

pub type GeneratedCodeU32Usize =
    GeneratedCode_5<usize, u32, usize, usize, usize, unsafe fn(u32, usize, usize, usize) -> usize>;

pub type GeneratedCodeUsizePtrUsize = GeneratedCode<usize, *mut usize, *mut usize>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCodeUsizeUsizeUsize {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<unsafe fn(usize, usize, usize, usize, isize, *mut *mut usize) -> usize>,
}

pub type GeneratedCodeUsizeMicrotaskQueue =
    GeneratedCode<usize, usize, *mut MicrotaskQueue, unsafe fn(usize, *mut MicrotaskQueue) -> usize>;

pub type GeneratedCodeUsize = GeneratedCode_4<usize, usize, unsafe fn(usize) -> usize>;

pub type GeneratedCodeU32Ptr = GeneratedCode<(), *const u32, *mut u32, unsafe fn(*const u32, *mut u32)>;

pub type GeneratedCodeI32Void = GeneratedCode_4<(), i32, unsafe fn(i32)>;

pub type GeneratedCodeVoidVoidVoid = GeneratedCode_5<
    (),
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void),
>;

pub type GeneratedCodeVoidVoidVoid_2 = GeneratedCode_2<
    (),
    *mut rt::c_void,
    *mut rt::c_void,
    *mut rt::c_void,
    unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void),
>;

pub type GeneratedCodeVoidVoid =
    GeneratedCode<(), *mut rt::c_void, *mut rt::c_void, unsafe fn(*mut rt::c_void, *mut rt::c_void)>;

pub type GeneratedCodeVoidVoid_2 = GeneratedCode_4<(), *mut rt::c_void, unsafe fn(*mut rt::c_void)>;

impl GeneratedCodeUsizeI32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn from_code(isolate: *mut Isolate, code: Tagged<Code>) -> Self {
        Self::from_address(isolate, Code::instruction_start(code.arrow()))
    }

    #[inline]
    pub unsafe fn call(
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
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9),
        )
    }

    #[inline]
    pub unsafe fn call_sandboxed(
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
        Self::call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9)
    }
}

impl GeneratedCodeU32Usize {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32, args_2: usize, args_3: usize, args_4: usize) -> usize {
        rt::call_machine_code::<usize, (u32, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, fn_ptr: Option<unsafe fn(u32, usize, usize, usize) -> usize>) -> Self {
        Self { isolate, fn_ptr, _of: std::marker::PhantomData }
    }
}

impl GeneratedCodeUsizeUsizeUsize {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: usize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
        args_5: isize,
        args_6: *mut *mut usize,
    ) -> usize {
        rt::call_machine_code::<usize, (usize, usize, usize, usize, isize, *mut *mut usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4, args_5, args_6),
        )
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        fn_ptr: Option<unsafe fn(usize, usize, usize, usize, isize, *mut *mut usize) -> usize>,
    ) -> Self {
        Self { isolate, fn_ptr }
    }
}

impl GeneratedCodeUsizeMicrotaskQueue {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: usize, args_2: *mut MicrotaskQueue) -> usize {
        rt::call_machine_code::<usize, (usize, *mut MicrotaskQueue)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, fn_ptr: Option<unsafe fn(usize, *mut MicrotaskQueue) -> usize>) -> Self {
        Self { isolate, fn_ptr, _of: std::marker::PhantomData }
    }
}

impl<Return: Copy> GeneratedCode<Return, f32, f32, unsafe fn(f32, f32) -> Return> {
    #[inline]
    pub unsafe fn from_code(isolate: *mut Isolate, code: Tagged<Code>) -> Self
    where
        Self: FromAddress_9,
    {
        <Self as FromAddress_9>::from_address(isolate, Code::instruction_start(code.arrow()))
    }
}

impl<Args0: Copy> GeneratedCode_2<i32, Args0, Args0, Args0> {
    #[inline]
    pub unsafe fn from_code(isolate: *mut Isolate, code: Tagged<Code>) -> Self
    where
        Self: FromAddress_10,
    {
        <Self as FromAddress_10>::from_address(isolate, Code::instruction_start(code.arrow()))
    }
}

impl<Return: Copy, Args0: Copy> GeneratedCode_4<Return, Args0> {
    #[inline]
    pub unsafe fn from_code(isolate: *mut Isolate, code: Tagged<Code>) -> Self
    where
        Self: FromAddress_11,
    {
        <Self as FromAddress_11>::from_address(isolate, Code::instruction_start(code.arrow()))
    }
}

impl<Return: Copy> GeneratedCode_3<Return> {
    #[inline]
    pub unsafe fn from_code(isolate: *mut Isolate, code: Tagged<Code>) -> Self
    where
        Self: FromAddress,
    {
        <Self as FromAddress>::from_address(isolate, Code::instruction_start(code.arrow()))
    }

    #[inline]
    pub unsafe fn call_sandboxed(this: *mut Self) -> Return
    where
        Self: Call<Return>,
    {
        <Self as Call<Return>>::call(this)
    }
}

impl<Return: Copy, Args0: Copy> GeneratedCode<Return, Args0, Args0, unsafe fn(Args0, Args0) -> Return> {
    #[inline]
    pub unsafe fn call_sandboxed(this: *mut Self, args: Args0, args_2: Args0) -> Return
    where
        Self: Call_5<Args0, Return>,
    {
        <Self as Call_5<Args0, Return>>::call(this, args, args_2)
    }
}

impl<Return: Copy, Args0: Copy, Args9: Copy> GeneratedCode_6<Return, Args0, Args9> {
    #[inline]
    pub unsafe fn call_sandboxed(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Args0,
        args_6: Args0,
        args_7: Args0,
        args_8: Args0,
        args_9: Args0,
        args_10: Args9,
    ) -> Return
    where
        Self: Call_7<Args0, Args9, Return>,
    {
        <Self as Call_7<Args0, Args9, Return>>::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl<Return: Copy, Args0: Copy> GeneratedCode_4<Return, Args0, unsafe fn(Args0) -> Return> {
    #[inline]
    pub unsafe fn call_sandboxed(this: *mut Self, args: Args0) -> Return
    where
        Self: Call_2<Args0, Return>,
    {
        <Self as Call_2<Args0, Return>>::call(this, args)
    }
}

impl<Return: Copy, Args0: Copy, Args1: Copy, Args2: Copy>
    GeneratedCode_2<Return, Args0, Args1, Args2, unsafe fn(Args0, Args1, Args2) -> Return>
{
    #[inline]
    pub unsafe fn call_sandboxed(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2) -> Return
    where
        Self: Call_3<Args0, Args1, Args2, Return>,
    {
        <Self as Call_3<Args0, Args1, Args2, Return>>::call(this, args, args_2, args_3)
    }
}

impl<Return: Copy, Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy>
    GeneratedCode_5<Return, Args0, Args1, Args2, Args3, unsafe fn(Args0, Args1, Args2, Args3) -> Return>
{
    #[inline]
    pub unsafe fn call_sandboxed(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2, args_4: Args3) -> Return
    where
        Self: Call_4<Args0, Args1, Args2, Args3, Return>,
    {
        <Self as Call_4<Args0, Args1, Args2, Args3, Return>>::call(this, args, args_2, args_3, args_4)
    }
}

impl<Args0: Copy, Args1: Copy, Args10: Copy, Args11: Copy> GeneratedCodeIsize<Args0, Args1, Args10, Args11> {
    #[inline]
    pub unsafe fn call_sandboxed(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args0,
        args_4: Args1,
        args_5: Args0,
        args_6: Args1,
        args_7: Args0,
        args_8: Args1,
        args_9: Args0,
        args_10: Args1,
        args_11: Args10,
        args_12: Args11,
        args_13: Args10,
        args_14: Args11,
        args_15: Args10,
        args_16: Args11,
        args_17: Args10,
        args_18: Args11,
        args_19: Args10,
        args_20: Args11,
    ) -> isize
    where
        Self: Call_6<Args0, Args1, Args10, Args11>,
    {
        <Self as Call_6<Args0, Args1, Args10, Args11>>::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

pub trait FromAddress_6: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_5: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_8: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_9: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_10: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_2: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_7: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_12: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_11: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_3: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_4: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

#[cfg(feature = "unittests")]
impl FromAddress_6 for GeneratedCodeI32Ptr {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeI32Ptr::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_5 for GeneratedCodeF64F64F64 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64F64F64::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_6 for GeneratedCodeF64F64F64_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64F64F64_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_8 for GeneratedCodeF64F64 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64F64::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_5 for GeneratedCodeIsizeIsizeF64 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeIsizeIsizeF64::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<f64> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<f64>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_9 for GeneratedCodeF32F32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF32F32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<*mut i32> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<*mut i32>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_10 for GeneratedCodeF64I32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64I32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_10 for GeneratedCodeF32I32F32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF32I32F32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_9 for GeneratedCodeF32I32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF32I32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeI32I32I32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeI32I32I32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeI32I32U32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeI32I32U32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_7 for GeneratedCodeI32I32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeI32I32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeI32U32I32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeI32U32I32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeI32U32U32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeI32U32U32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_12 for GeneratedCodeI32I32_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeI32I32_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_11 for GeneratedCode_4<i32, isize> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_4<i32, isize>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeU32I32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeU32I32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeU32U32U32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeU32U32U32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_7 for GeneratedCodeU32U32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeU32U32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeVoidI32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeVoidI32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_3 for GeneratedCodeVoidVoidI32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeVoidVoidI32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeVoidVoidI32_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeVoidVoidI32_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_7 for GeneratedCodeVoidI32_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeVoidI32_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "testing")]
impl FromAddress for GeneratedCode_3<i32> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<i32>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_4 for GeneratedCodeF64IsizeF64 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64IsizeF64::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_4 for GeneratedCodeF64IsizeIsize {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64IsizeIsize::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_5 for GeneratedCodeF64Isize {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64Isize::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_4 for GeneratedCodeF64IsizeF64_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64IsizeF64_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_4 for GeneratedCodeIsizeF64F64 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeIsizeF64F64::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_4 for GeneratedCodeIsizeIsizeIsize {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeIsizeIsizeIsize::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_4 for GeneratedCodeIsizeIsizeIsize_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeIsizeIsizeIsize_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_5 for GeneratedCodeIsizeIsizeIsize_3 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeIsizeIsizeIsize_3::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_6 for GeneratedCodeIsizeIsizeIsize_4 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeIsizeIsizeIsize_4::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_8 for GeneratedCodeIsize_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeIsize_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<isize> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<isize>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<i16> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<i16>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<i8> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<i8>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<u8> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<u8>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_3 for GeneratedCodeF64U32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF64U32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_11 for GeneratedCode_4<u32, f64> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_4<u32, f64>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_3 for GeneratedCodeF32U32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeF32U32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_3 for GeneratedCodeU32U32F32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeU32U32F32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_3 for GeneratedCodeU32U32U32_2 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeU32U32U32_2::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_2 for GeneratedCodeU32U32U32_3 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeU32U32U32_3::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_12 for GeneratedCodeU32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self { GeneratedCodeU32::from_address(isolate, addr) }
}

#[cfg(feature = "unittests")]
impl FromAddress_3 for GeneratedCodeUsizeUsizeU32 {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeUsizeUsizeU32::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<u32> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<u32>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress_8 for GeneratedCodeUsize {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        GeneratedCodeUsize::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<usize> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<usize>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<u16> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<u16>>::from_address(isolate, addr)
    }
}

#[cfg(feature = "unittests")]
impl FromAddress for GeneratedCode_3<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        <GeneratedCode_3<*mut rt::c_void>>::from_address(isolate, addr)
    }
}

pub trait Call_5<Args0, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0, args_2: Args0) -> Return;
}

pub trait Call_7<Args0, Args9, Return>: Sized {
    unsafe fn call(
        this: *mut Self,
        args: Args0,
        args_2: Args0,
        args_3: Args0,
        args_4: Args0,
        args_5: Args0,
        args_6: Args0,
        args_7: Args0,
        args_8: Args0,
        args_9: Args0,
        args_10: Args9,
    ) -> Return;
}

pub trait Call_2<Args0, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0) -> Return;
}

pub trait Call<Return>: Sized {
    unsafe fn call(this: *mut Self) -> Return;
}

pub trait Call_3<Args0, Args1, Args2, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2) -> Return;
}

pub trait Call_4<Args0, Args1, Args2, Args3, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2, args_4: Args3) -> Return;
}

pub trait Call_6<Args0, Args1, Args10, Args11>: Sized {
    unsafe fn call(
        this: *mut Self,
        args: Args0,
        args_2: Args1,
        args_3: Args0,
        args_4: Args1,
        args_5: Args0,
        args_6: Args1,
        args_7: Args0,
        args_8: Args1,
        args_9: Args0,
        args_10: Args1,
        args_11: Args10,
        args_12: Args11,
        args_13: Args10,
        args_14: Args11,
        args_15: Args10,
        args_16: Args11,
        args_17: Args10,
        args_18: Args11,
        args_19: Args10,
        args_20: Args11,
    ) -> isize;
}

#[cfg(feature = "unittests")]
impl Call_5<*mut i32, bool> for GeneratedCodeI32Ptr {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        GeneratedCodeI32Ptr::call(this, args, args_2)
    }
}

#[cfg(feature = "unittests")]
impl Call_7<f64, isize, f64> for GeneratedCodeF64F64F64 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: isize,
    ) -> f64 {
        GeneratedCodeF64F64F64::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_5<f64, f64> for GeneratedCodeF64F64F64_2 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: f64, args_2: f64) -> f64 {
        GeneratedCodeF64F64F64_2::call(this, args, args_2)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<f64, f64> for GeneratedCodeF64F64 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: f64) -> f64 { GeneratedCodeF64F64::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call_7<isize, f64, f64> for GeneratedCodeIsizeIsizeF64 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: f64,
    ) -> f64 {
        GeneratedCodeIsizeIsizeF64::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call<f64> for GeneratedCode_3<f64> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> f64 { <GeneratedCode_3<f64>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<*mut i32> for GeneratedCode_3<*mut i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> *mut i32 { <GeneratedCode_3<*mut i32>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call_3<i32, i32, i32, i32> for GeneratedCodeI32I32I32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        GeneratedCodeI32I32I32::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<i32, i32, u32, i32> for GeneratedCodeI32I32U32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        GeneratedCodeI32I32U32::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_5<i32, i32> for GeneratedCodeI32I32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: i32, args_2: i32) -> i32 { GeneratedCodeI32I32::call(this, args, args_2) }
}

#[cfg(feature = "unittests")]
impl Call_3<i32, u32, i32, i32> for GeneratedCodeI32U32I32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        GeneratedCodeI32U32I32::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<i32, u32, u32, i32> for GeneratedCodeI32U32U32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        GeneratedCodeI32U32U32::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<i32, i32> for GeneratedCodeI32I32_2 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: i32) -> i32 { GeneratedCodeI32I32_2::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call_2<isize, i32> for GeneratedCode_4<i32, isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: isize) -> i32 { <GeneratedCode_4<i32, isize>>::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call_3<u32, i32, u32, i32> for GeneratedCodeU32I32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        GeneratedCodeU32I32::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<u32, u32, u32, i32> for GeneratedCodeU32U32U32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 {
        GeneratedCodeU32U32U32::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_5<u32, i32> for GeneratedCodeU32U32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32, args_2: u32) -> i32 { GeneratedCodeU32U32::call(this, args, args_2) }
}

#[cfg(feature = "unittests")]
impl Call_2<u32, i32> for GeneratedCode_4<i32, u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32) -> i32 { <GeneratedCode_4<i32, u32>>::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call_2<usize, i32> for GeneratedCode_4<i32, usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: usize) -> i32 { <GeneratedCode_4<i32, usize>>::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call_3<*mut rt::c_void, *mut rt::c_void, i32, i32> for GeneratedCodeVoidI32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: i32) -> i32 {
        GeneratedCodeVoidI32::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_4<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, i32> for GeneratedCodeVoidVoidI32 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) -> i32 {
        GeneratedCodeVoidVoidI32::call(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, i32> for GeneratedCodeVoidVoidI32_2 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: *mut rt::c_void) -> i32 {
        GeneratedCodeVoidVoidI32_2::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_5<*mut rt::c_void, i32> for GeneratedCodeVoidI32_2 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) -> i32 {
        GeneratedCodeVoidI32_2::call(this, args, args_2)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<*mut rt::c_void, i32> for GeneratedCode_4<i32, *mut rt::c_void> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut rt::c_void) -> i32 {
        <GeneratedCode_4<i32, *mut rt::c_void>>::call(this, args)
    }
}

#[cfg(feature = "testing")]
impl Call<i32> for GeneratedCode_3<i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> i32 { <GeneratedCode_3<i32>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call_6<f64, f64, f64, f64> for GeneratedCodeF64IsizeF64 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
        args_11: f64,
        args_12: f64,
        args_13: f64,
        args_14: f64,
        args_15: f64,
        args_16: f64,
        args_17: f64,
        args_18: f64,
        args_19: f64,
        args_20: f64,
    ) -> isize {
        GeneratedCodeF64IsizeF64::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_6<f64, f64, isize, isize> for GeneratedCodeF64IsizeIsize {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
        args_11: isize,
        args_12: isize,
        args_13: isize,
        args_14: isize,
        args_15: isize,
        args_16: isize,
        args_17: isize,
        args_18: isize,
        args_19: isize,
        args_20: isize,
    ) -> isize {
        GeneratedCodeF64IsizeIsize::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_7<f64, f64, isize> for GeneratedCodeF64Isize {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
    ) -> isize {
        GeneratedCodeF64Isize::call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

#[cfg(feature = "unittests")]
impl Call_6<f64, isize, f64, isize> for GeneratedCodeF64IsizeF64_2 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: f64,
        args_2: isize,
        args_3: f64,
        args_4: isize,
        args_5: f64,
        args_6: isize,
        args_7: f64,
        args_8: isize,
        args_9: f64,
        args_10: isize,
        args_11: f64,
        args_12: isize,
        args_13: f64,
        args_14: isize,
        args_15: f64,
        args_16: isize,
        args_17: f64,
        args_18: isize,
        args_19: f64,
        args_20: isize,
    ) -> isize {
        GeneratedCodeF64IsizeF64_2::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_6<isize, f64, isize, f64> for GeneratedCodeIsizeF64F64 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: isize,
        args_2: f64,
        args_3: isize,
        args_4: f64,
        args_5: isize,
        args_6: f64,
        args_7: isize,
        args_8: f64,
        args_9: isize,
        args_10: f64,
        args_11: isize,
        args_12: f64,
        args_13: isize,
        args_14: f64,
        args_15: isize,
        args_16: f64,
        args_17: isize,
        args_18: f64,
        args_19: isize,
        args_20: f64,
    ) -> isize {
        GeneratedCodeIsizeF64F64::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_3<isize, f64, isize, isize> for GeneratedCodeIsizeF64 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        GeneratedCodeIsizeF64::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_6<isize, isize, f64, f64> for GeneratedCodeIsizeIsizeIsize {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
        args_11: f64,
        args_12: f64,
        args_13: f64,
        args_14: f64,
        args_15: f64,
        args_16: f64,
        args_17: f64,
        args_18: f64,
        args_19: f64,
        args_20: f64,
    ) -> isize {
        GeneratedCodeIsizeIsizeIsize::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_6<isize, isize, isize, isize> for GeneratedCodeIsizeIsizeIsize_2 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
        args_11: isize,
        args_12: isize,
        args_13: isize,
        args_14: isize,
        args_15: isize,
        args_16: isize,
        args_17: isize,
        args_18: isize,
        args_19: isize,
        args_20: isize,
    ) -> isize {
        GeneratedCodeIsizeIsizeIsize_2::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_7<isize, isize, isize> for GeneratedCodeIsizeIsizeIsize_3 {
    #[inline(always)]
    unsafe fn call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
    ) -> isize {
        GeneratedCodeIsizeIsizeIsize_3::call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

#[cfg(feature = "unittests")]
impl Call_5<isize, isize> for GeneratedCodeIsizeIsizeIsize_4 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: isize, args_2: isize) -> isize {
        GeneratedCodeIsizeIsizeIsize_4::call(this, args, args_2)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<isize, isize> for GeneratedCodeIsize_2 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: isize) -> isize { GeneratedCodeIsize_2::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call<isize> for GeneratedCode_3<isize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> isize { <GeneratedCode_3<isize>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<i16> for GeneratedCode_3<i16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> i16 { <GeneratedCode_3<i16>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<i8> for GeneratedCode_3<i8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> i8 { <GeneratedCode_3<i8>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<u8> for GeneratedCode_3<u8> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u8 { <GeneratedCode_3<u8>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call_4<f64, f64, f64, f64, u32> for GeneratedCodeF64U32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        GeneratedCodeF64U32::call(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl Call_4<f32, f32, f32, f32, u32> for GeneratedCodeF32U32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        GeneratedCodeF32U32::call(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl Call_4<u32, u32, f32, f64, u32> for GeneratedCodeU32U32F32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        GeneratedCodeU32U32F32::call(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl Call_4<u32, u32, u32, u32, u32> for GeneratedCodeU32U32U32_2 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        GeneratedCodeU32U32U32_2::call(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl Call_3<u32, u32, u32, u32> for GeneratedCodeU32U32U32_3 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 {
        GeneratedCodeU32U32U32_3::call(this, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<u32, u32> for GeneratedCodeU32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32) -> u32 { GeneratedCodeU32::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call_4<usize, usize, usize, usize, u32> for GeneratedCodeUsizeUsizeU32 {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: usize, args_2: usize, args_3: usize, args_4: usize) -> u32 {
        GeneratedCodeUsizeUsizeU32::call(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl Call<u32> for GeneratedCode_3<u32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u32 { <GeneratedCode_3<u32>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call_2<i32, usize> for GeneratedCode_4<usize, i32> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: i32) -> usize { <GeneratedCode_4<usize, i32>>::call(this, args) }
}

impl Call_4<u32, usize, usize, usize, usize> for GeneratedCodeU32Usize {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: u32, args_2: usize, args_3: usize, args_4: usize) -> usize {
        GeneratedCodeU32Usize::call(this, args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
impl Call_2<usize, usize> for GeneratedCodeUsize {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: usize) -> usize { GeneratedCodeUsize::call(this, args) }
}

#[cfg(feature = "unittests")]
impl Call<usize> for GeneratedCode_3<usize> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> usize { <GeneratedCode_3<usize>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<u16> for GeneratedCode_3<u16> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> u16 { <GeneratedCode_3<u16>>::call(this) }
}

#[cfg(feature = "unittests")]
impl Call<*mut rt::c_void> for GeneratedCode_3<*mut rt::c_void> {
    #[inline(always)]
    unsafe fn call(this: *mut Self) -> *mut rt::c_void { <GeneratedCode_3<*mut rt::c_void>>::call(this) }
}

/// Allow to use {GeneratedCode<ret(arg1, arg2)>} instead of
/// {GeneratedCode<ret, arg1, arg2>}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCodeFn<T> {
    pub base: T,
}

impl GeneratedCodeFn<GeneratedCodeU32Usize> {
    /// Automatically convert from {GeneratedCode<ret, arg1, arg2>} to
    /// {GeneratedCode<ret(arg1, arg2)>}.
    #[inline]
    pub unsafe fn new(other: GeneratedCodeU32Usize) -> Self {
        Self { base: GeneratedCodeU32Usize::new(other.isolate, other.fn_ptr) }
    }
}

impl GeneratedCodeFn<GeneratedCodeUsizeUsizeUsize> {
    #[inline]
    pub unsafe fn new(other: GeneratedCodeUsizeUsizeUsize) -> Self {
        Self { base: GeneratedCodeUsizeUsizeUsize::new(other.isolate, other.fn_ptr) }
    }
}

impl GeneratedCodeFn<GeneratedCodeUsizeMicrotaskQueue> {
    #[inline]
    pub unsafe fn new(other: GeneratedCodeUsizeMicrotaskQueue) -> Self {
        Self { base: GeneratedCodeUsizeMicrotaskQueue::new(other.isolate, other.fn_ptr) }
    }
}
