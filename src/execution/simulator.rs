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
use crate::test_::common::call_tester::{CallSandboxed, CallSandboxedI32, CallSandboxedWith2Args};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::common::call_tester;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::common::call_tester::{
    FromAddress_2, FromAddress_3, FromAddress_4, FromAddress_5, FromAddress_6, FromAddress_7, FromAddress_8,
    FromAddress_9,
};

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
    pub unsafe fn js_limit_from_c_limit(isolate: Ptr<Isolate>, c_limit: usize) -> usize { c_limit }

    #[inline]
    pub unsafe fn get_central_stack_view(isolate: Ptr<Isolate>) -> Vector<u8> {
        let upper_bound = Stack::get_stack_start().to_usize();
        let size = isolate.stack_size().wrapping_add(Self::js_stack_limit_margin() as usize);
        let lower_bound = upper_bound.wrapping_sub(size);
        vector_of_with_size(Ptr::new(lower_bound as *mut u8), size)
    }

    #[inline]
    pub unsafe fn js_stack_limit_margin() -> i32 { 40 * KB }

    /// Returns the current stack address on the native stack frame.
    /// The returned address is comparable with JS stack address.
    #[inline]
    pub unsafe fn register_js_stack_comparable_address(isolate: Ptr<Isolate>) -> usize { get_current_stack_position() }
}

/// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
/// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode<T> {
    pub isolate: Ptr<Isolate>,
    pub fn_ptr: Option<T>,
}

pub type GeneratedCodeF64F64 = GeneratedCode<unsafe fn(f64, f64, f64, f64, f64, f64, f64, f64, f64, isize) -> f64>;

pub type GeneratedCodeIsizeF64 =
    GeneratedCode<unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, f64) -> f64>;

pub type GeneratedCodeI32Ptr = GeneratedCode<unsafe fn(i32, *mut i32, *mut i32, *mut i32) -> i32>;

pub type GeneratedCodeIsizePtr = GeneratedCode<unsafe fn(isize, *mut isize, *mut isize, *mut isize) -> i32>;

pub type GeneratedCodeI16 = GeneratedCode<unsafe fn(i16, *mut i16, *mut i16, *mut i16) -> i32>;

pub type GeneratedCodeI8 = GeneratedCode<unsafe fn(i8, *mut i8, *mut i8, *mut i8) -> i32>;

pub type GeneratedCodeUsizePtr = GeneratedCode<unsafe fn(*mut usize, *mut usize, *mut usize, *mut usize) -> i32>;

pub type GeneratedCodeI32 =
    GeneratedCode<unsafe fn(usize, i32, *const u8, *const u8, *mut i32, i32, i32, *mut Isolate, usize) -> i32>;

pub type GeneratedCodeVoidVoid = GeneratedCode<
    unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32,
>;

pub type GeneratedCodeVoid =
    GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32>;

pub type GeneratedCodeF64IsizeF64 = GeneratedCode<
    unsafe fn(
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) -> isize,
>;

pub type GeneratedCodeF64IsizeIsize = GeneratedCode<
    unsafe fn(
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
    ) -> isize,
>;

pub type GeneratedCodeF64Isize = GeneratedCode<unsafe fn(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64) -> isize>;

pub type GeneratedCodeIsizeF64F64 = GeneratedCode<
    unsafe fn(
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
    ) -> isize,
>;

pub type GeneratedCodeF64IsizeIsize_2 = GeneratedCode<
    unsafe fn(
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
        isize,
        f64,
    ) -> isize,
>;

pub type GeneratedCodeF64IsizeIsize_3 =
    GeneratedCode<unsafe fn(isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize) -> isize>;

pub type GeneratedCodeIsizeF64Isize = GeneratedCode<
    unsafe fn(
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
        f64,
    ) -> isize,
>;

pub type GeneratedCodeIsizeIsize = GeneratedCode<
    unsafe fn(
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
        isize,
    ) -> isize,
>;

pub type GeneratedCodeIsizeIsize_2 =
    GeneratedCode<unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize>;

pub type GeneratedCodeF64U32 = GeneratedCode<unsafe fn(f64, f64, f64, f64) -> u32>;

pub type GeneratedCodeF32 = GeneratedCode<unsafe fn(f32, f32, f32, f32) -> u32>;

pub type GeneratedCodeU32F32 = GeneratedCode<unsafe fn(u32, u32, f32, f64) -> u32>;

pub type GeneratedCodeU32U32 = GeneratedCode<unsafe fn(u32, u32, u32, u32) -> u32>;

pub type GeneratedCodeUsizeU32 = GeneratedCode<unsafe fn(usize, usize, usize, usize) -> u32>;

pub type GeneratedCodeUsizeUsizeU32 = GeneratedCode<unsafe fn(u32, usize, usize, usize) -> usize>;

pub type GeneratedCodeUsizeUsizeUsize =
    GeneratedCode<unsafe fn(usize, usize, usize, usize, isize, *mut Ptr<usize>) -> usize>;

impl GeneratedCodeI32 {
    #[inline]
    pub unsafe fn from_address_i32_str(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_usize_str(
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
    pub unsafe fn call_sandboxed_i32_usize(
        &self,
        args: usize,
        args_2: i32,
        args_3: Ptr<u8>,
        args_4: Ptr<u8>,
        args_5: Ptr<i32>,
        args_6: i32,
        args_7: i32,
        args_8: Ptr<Isolate>,
        args_9: usize,
    ) -> i32 {
        Self::call_usize_str(
            self.p().raw(),
            args,
            args_2,
            args_3.raw(),
            args_4.raw(),
            args_5.raw(),
            args_6,
            args_7,
            args_8.raw(),
            args_9,
        )
    }
}

impl GeneratedCodeUsizeUsizeU32 {
    #[inline]
    pub unsafe fn from_address_usize_u32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_u32_usize(this: *mut Self, args: u32, args_2: usize, args_3: usize, args_4: usize) -> usize {
        rt::call_machine_code::<usize, (u32, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeUsizeUsizeUsize {
    #[inline]
    pub unsafe fn from_address_usize_usize_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_usize_usize_usize(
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
}

impl GeneratedCode<unsafe fn(usize, *mut MicrotaskQueue) -> usize> {
    #[inline]
    pub unsafe fn from_address_usize_usize_microtask_queue(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_usize_microtask_queue(this: *mut Self, args: usize, args_2: *mut MicrotaskQueue) -> usize {
        rt::call_machine_code::<usize, (usize, *mut MicrotaskQueue)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl<T: Copy> GeneratedCode<T> {
    #[inline]
    pub unsafe fn from_code(isolate: Ptr<Isolate>, code: Tagged<Code>) -> Self
    where
        Self: FromAddress,
    {
        <Self as FromAddress>::from_address(isolate.raw(), code.instruction_start())
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, fn_ptr: Option<T>) -> Self { Self { isolate, fn_ptr } }
}

impl<T: Copy, Return: Copy> GeneratedCode<unsafe fn(*mut T, *mut T) -> Return> {
    #[inline]
    pub unsafe fn call_sandboxed_ptr(&self, args: Ptr<T>, args_2: Ptr<T>) -> Return
    where
        Self: CallWith2ArgsI32<T, Return>,
    {
        <Self as CallWith2ArgsI32<T, Return>>::call(self.p().raw(), args.raw(), args_2.raw())
    }
}

impl<Args0: Copy, Args9: Copy, Return: Copy>
    GeneratedCode<unsafe fn(Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args0, Args9) -> Return>
{
    #[inline]
    pub unsafe fn call_sandboxed_with_10_args(
        &self,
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
        Self: CallWith10Args<Args0, Args9, Return>,
    {
        <Self as CallWith10Args<Args0, Args9, Return>>::call(
            self.p().raw(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
        )
    }
}

impl<Args0: Copy, Return: Copy> GeneratedCode<unsafe fn(Args0, Args0) -> Return> {
    #[inline]
    pub unsafe fn call_sandboxed_with_2_args(&self, args: Args0, args_2: Args0) -> Return
    where
        Self: CallWith2Args<Args0, Return>,
    {
        <Self as CallWith2Args<Args0, Return>>::call(self.p().raw(), args, args_2)
    }
}

impl<Args0: Copy, Return: Copy> GeneratedCode<unsafe fn(Args0) -> Return> {
    #[inline]
    pub unsafe fn call_sandboxed_with_arg(&self, args: Args0) -> Return
    where
        Self: CallWithArgs<Args0, Return>,
    {
        <Self as CallWithArgs<Args0, Return>>::call(self.p().raw(), args)
    }
}

impl<Return: Copy> GeneratedCode<unsafe fn() -> Return> {
    #[inline]
    pub unsafe fn call_sandboxed(&self) -> Return
    where
        Self: Call<Return>,
    {
        <Self as Call<Return>>::call(self.p().raw())
    }
}

impl<T: Copy> GeneratedCode<unsafe fn() -> *mut T> {
    #[inline]
    pub unsafe fn call_sandboxed_2(&self) -> Ptr<T>
    where
        Self: Call_2<T>,
    {
        Ptr::new(<Self as Call_2<T>>::call(self.p().raw()))
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Return: Copy> GeneratedCode<unsafe fn(Args0, Args1, Args2) -> Return> {
    #[inline]
    pub unsafe fn call_sandboxed_with_3_args(&self, args: Args0, args_2: Args1, args_3: Args2) -> Return
    where
        Self: CallWith3Args<Args0, Args1, Args2, Return>,
    {
        <Self as CallWith3Args<Args0, Args1, Args2, Return>>::call(self.p().raw(), args, args_2, args_3)
    }
}

impl<Args0: Copy, Args1: Copy, Args10: Copy, Args11: Copy>
    GeneratedCode<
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
    >
{
    #[inline]
    pub unsafe fn call_sandboxed_with_20_args(
        &self,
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
        Self: CallWith20Args<Args0, Args1, Args10, Args11>,
    {
        <Self as CallWith20Args<Args0, Args1, Args10, Args11>>::call(
            self.p().raw(),
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
            args_8,
            args_9,
            args_10,
            args_11,
            args_12,
            args_13,
            args_14,
            args_15,
            args_16,
            args_17,
            args_18,
            args_19,
            args_20,
        )
    }
}

impl<Args0: Copy, Args1: Copy, Args2: Copy, Args3: Copy, Return: Copy>
    GeneratedCode<unsafe fn(Args0, Args1, Args2, Args3) -> Return>
{
    #[inline]
    pub unsafe fn call_sandboxed_with_4_args(&self, args: Args0, args_2: Args1, args_3: Args2, args_4: Args3) -> Return
    where
        Self: CallWith4Args<Args0, Args1, Args2, Args3, Return>,
    {
        <Self as CallWith4Args<Args0, Args1, Args2, Args3, Return>>::call(self.p().raw(), args, args_2, args_3, args_4)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut i32, *mut i32) -> bool> as FromAddress_5: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_bool);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64F64 as FromAddress_4: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f64, f64) -> f64> as FromAddress_5: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_f64_isolate);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f64) -> f64> as FromAddress_7: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_f64_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeF64 as FromAddress_4: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_f64_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> f64> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f32, f32) -> f32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_f32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> *mut i32> as FromAddress_9: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_ptr);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f64, f64, f64) -> i32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f32, f32, f32) -> i32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_f32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f32, f32) -> i32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_isolate_f32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, i32, i32) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_i32_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, i32, u32) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_u32_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, i32) -> i32> as FromAddress_6: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_isolate_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, u32, i32) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_i32_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, u32, u32) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_u32_i32_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32) -> i32> as FromAddress_8: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_usize_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize) -> i32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_usize_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, i32, u32) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, u32, u32) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_u32_u32_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, u32) -> i32> as FromAddress_6: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_isolate_u32);
rt::forward!(GeneratedCodeI32 as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_str);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, i32) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_i32_void);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeVoid as FromAddress_2: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_void_isolate);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_void_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> i32> as FromAddress_6: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32_isolate_void);
#[cfg(feature = "testing")]
rt::forward!(GeneratedCode<unsafe fn() -> i32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64IsizeF64 as FromAddress_3: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64IsizeIsize as FromAddress_3: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_f64_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64Isize as FromAddress_4: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_f64_isolate);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeF64F64 as FromAddress_3: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_f64_f64_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64IsizeIsize_2 as FromAddress_3: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_isize_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeF64Isize as FromAddress_3: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_isize_f64_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeIsize as FromAddress_3: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_isize_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeIsize_2 as FromAddress_4: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_isize_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize, isize) -> isize> as FromAddress_5: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_isolate);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize) -> isize> as FromAddress_7: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> isize> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> i16> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i16);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> i8> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_i8);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> u8> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u8);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64U32 as FromAddress_2: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f64) -> u32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF32 as FromAddress_2: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_f32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeU32F32 as FromAddress_2: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_f64_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeU32U32 as FromAddress_2: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_u32_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, u32, u32) -> u32> as call_tester::FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_isolate_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32) -> u32> as FromAddress_8: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeUsizeU32 as FromAddress_2: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> u32> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u32_isolate);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(usize) -> usize> as FromAddress_7: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_usize_usize_isolate);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> usize> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_usize_isolate);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> u16> as FromAddress: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_u16);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> *mut rt::c_void> as FromAddress_9: from_address(isolate: *mut Isolate, addr: usize) -> Self = Self::from_address_void_ptr);

pub trait FromAddress: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut i32, *mut i32) -> bool> as CallWith2ArgsI32<i32, bool>: call(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool = Self::call_i32_ptr_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64F64 as CallWith10Args<f64, isize, f64>: call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64, args_5: f64, args_6: f64, args_7: f64, args_8: f64, args_9: f64, args_10: isize) -> f64 = Self::call_f64_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f64, f64) -> f64> as CallWith2Args<f64, f64>: call(this: *mut Self, args: f64, args_2: f64) -> f64 = Self::call_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f64) -> f64> as CallWithArgs<f64, f64>: call(this: *mut Self, args: f64) -> f64 = Self::call_with_arg_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeF64 as CallWith10Args<isize, f64, f64>: call(this: *mut Self, args: isize, args_2: isize, args_3: isize, args_4: isize, args_5: isize, args_6: isize, args_7: isize, args_8: isize, args_9: isize, args_10: f64) -> f64 = Self::call_isize_isize_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> f64> as Call<f64>: call(this: *mut Self) -> f64 = Self::call_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> *mut i32> as Call_2<i32>: call(this: *mut Self) -> *mut i32 = Self::call_i32_ptr);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, i32, i32) -> i32> as CallWith3Args<i32, i32, i32, i32>: call(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 = Self::call_with_3_args_3);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, i32, u32) -> i32> as CallWith3Args<i32, i32, u32, i32>: call(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 = Self::call_i32_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, i32) -> i32> as CallWith2Args<i32, i32>: call(this: *mut Self, args: i32, args_2: i32) -> i32 = Self::call_with_2_args_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, u32, i32) -> i32> as CallWith3Args<i32, u32, i32, i32>: call(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 = Self::call_i32_u32_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, u32, u32) -> i32> as CallWith3Args<i32, u32, u32, i32>: call(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 = Self::call_i32_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32) -> i32> as CallWithArgs<i32, i32>: call(this: *mut Self, args: i32) -> i32 = Self::call_with_arg_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize) -> i32> as CallWithArgs<isize, i32>: call(this: *mut Self, args: isize) -> i32 = Self::call_with_arg_i32_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, i32, u32) -> i32> as CallWith3Args<u32, i32, u32, i32>: call(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 = Self::call_u32_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, u32, u32) -> i32> as CallWith3Args<u32, u32, u32, i32>: call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 = Self::call_with_3_args_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, u32) -> i32> as CallWith2Args<u32, i32>: call(this: *mut Self, args: u32, args_2: u32) -> i32 = Self::call_with_2_args_3);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32) -> i32> as CallWithArgs<u32, i32>: call(this: *mut Self, args: u32) -> i32 = Self::call_with_arg_i32_3);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(usize) -> i32> as CallWithArgs<usize, i32>: call(this: *mut Self, args: usize) -> i32 = Self::call_usize_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> i32> as CallWith2ArgsI32<rt::c_void, i32>: call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) -> i32 = Self::call_with_2_args_i32_3);
#[cfg(feature = "testing")]
rt::forward!(GeneratedCode<unsafe fn() -> i32> as Call<i32>: call(this: *mut Self) -> i32 = Self::call_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64IsizeF64 as CallWith20Args<f64, f64, f64, f64>: call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64, args_5: f64, args_6: f64, args_7: f64, args_8: f64, args_9: f64, args_10: f64, args_11: f64, args_12: f64, args_13: f64, args_14: f64, args_15: f64, args_16: f64, args_17: f64, args_18: f64, args_19: f64, args_20: f64) -> isize = Self::call_with_20_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64IsizeIsize as CallWith20Args<f64, f64, isize, isize>: call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64, args_5: f64, args_6: f64, args_7: f64, args_8: f64, args_9: f64, args_10: f64, args_11: isize, args_12: isize, args_13: isize, args_14: isize, args_15: isize, args_16: isize, args_17: isize, args_18: isize, args_19: isize, args_20: isize) -> isize = Self::call_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64Isize as CallWith10Args<f64, f64, isize>: call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64, args_5: f64, args_6: f64, args_7: f64, args_8: f64, args_9: f64, args_10: f64) -> isize = Self::call_with_10_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeF64F64 as CallWith20Args<f64, isize, f64, isize>: call(this: *mut Self, args: f64, args_2: isize, args_3: f64, args_4: isize, args_5: f64, args_6: isize, args_7: f64, args_8: isize, args_9: f64, args_10: isize, args_11: f64, args_12: isize, args_13: f64, args_14: isize, args_15: f64, args_16: isize, args_17: f64, args_18: isize, args_19: f64, args_20: isize) -> isize = Self::call_f64_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64IsizeIsize_2 as CallWith20Args<isize, f64, isize, f64>: call(this: *mut Self, args: isize, args_2: f64, args_3: isize, args_4: f64, args_5: isize, args_6: f64, args_7: isize, args_8: f64, args_9: isize, args_10: f64, args_11: isize, args_12: f64, args_13: isize, args_14: f64, args_15: isize, args_16: f64, args_17: isize, args_18: f64, args_19: isize, args_20: f64) -> isize = Self::call_isize_f64_f64);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize, f64, isize) -> isize> as CallWith3Args<isize, f64, isize, isize>: call(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize = Self::call_isize_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeF64Isize as CallWith20Args<isize, isize, f64, f64>: call(this: *mut Self, args: isize, args_2: isize, args_3: isize, args_4: isize, args_5: isize, args_6: isize, args_7: isize, args_8: isize, args_9: isize, args_10: isize, args_11: f64, args_12: f64, args_13: f64, args_14: f64, args_15: f64, args_16: f64, args_17: f64, args_18: f64, args_19: f64, args_20: f64) -> isize = Self::call_isize_isize_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeIsize as CallWith20Args<isize, isize, isize, isize>: call(this: *mut Self, args: isize, args_2: isize, args_3: isize, args_4: isize, args_5: isize, args_6: isize, args_7: isize, args_8: isize, args_9: isize, args_10: isize, args_11: isize, args_12: isize, args_13: isize, args_14: isize, args_15: isize, args_16: isize, args_17: isize, args_18: isize, args_19: isize, args_20: isize) -> isize = Self::call_with_20_args_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeIsizeIsize_2 as CallWith10Args<isize, isize, isize>: call(this: *mut Self, args: isize, args_2: isize, args_3: isize, args_4: isize, args_5: isize, args_6: isize, args_7: isize, args_8: isize, args_9: isize, args_10: isize) -> isize = Self::call_with_10_args_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize, isize) -> isize> as CallWith2Args<isize, isize>: call(this: *mut Self, args: isize, args_2: isize) -> isize = Self::call_with_2_args_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize) -> isize> as CallWithArgs<isize, isize>: call(this: *mut Self, args: isize) -> isize = Self::call_with_arg_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> isize> as Call<isize>: call(this: *mut Self) -> isize = Self::call_isize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> i16> as Call<i16>: call(this: *mut Self) -> i16 = Self::call_i16);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> i8> as Call<i8>: call(this: *mut Self) -> i8 = Self::call_i8);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> u8> as Call<u8>: call(this: *mut Self) -> u8 = Self::call_u8);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF64U32 as CallWith4Args<f64, f64, f64, f64, u32>: call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 = Self::call_with_4_args_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeF32 as CallWith4Args<f32, f32, f32, f32, u32>: call(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 = Self::call_with_4_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeU32F32 as CallWith4Args<u32, u32, f32, f64, u32>: call(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 = Self::call_u32_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeU32U32 as CallWith4Args<u32, u32, u32, u32, u32>: call(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 = Self::call_with_4_args_3);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, u32, u32) -> u32> as CallWith3Args<u32, u32, u32, u32>: call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 = Self::call_with_3_args_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32) -> u32> as CallWithArgs<u32, u32>: call(this: *mut Self, args: u32) -> u32 = Self::call_with_arg_u32_2);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeUsizeU32 as CallWith4Args<usize, usize, usize, usize, u32>: call(this: *mut Self, args: usize, args_2: usize, args_3: usize, args_4: usize) -> u32 = Self::call_usize_usize_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> u32> as Call<u32>: call(this: *mut Self) -> u32 = Self::call_u32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32) -> usize> as CallWithArgs<i32, usize>: call(this: *mut Self, args: i32) -> usize = Self::call_with_arg_usize);
rt::forward!(GeneratedCodeUsizeUsizeU32 as CallWith4Args<u32, usize, usize, usize, usize>: call(this: *mut Self, args: u32, args_2: usize, args_3: usize, args_4: usize) -> usize = Self::call_u32_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(usize) -> usize> as CallWithArgs<usize, usize>: call(this: *mut Self, args: usize) -> usize = Self::call_usize_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> usize> as Call<usize>: call(this: *mut Self) -> usize = Self::call_usize);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> u16> as Call<u16>: call(this: *mut Self) -> u16 = Self::call_u16);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn() -> *mut rt::c_void> as Call_2<rt::c_void>: call(this: *mut Self) -> *mut rt::c_void = Self::call_void_ptr);

pub trait CallWith2ArgsI32<T, Return>: Sized {
    unsafe fn call(this: *mut Self, args: *mut T, args_2: *mut T) -> Return;
}

pub trait CallWith10Args<Args0, Args9, Return>: Sized {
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

pub trait CallWith2Args<Args0, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0, args_2: Args0) -> Return;
}

pub trait CallWithArgs<Args0, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0) -> Return;
}

pub trait Call<Return>: Sized {
    unsafe fn call(this: *mut Self) -> Return;
}

pub trait Call_2<T>: Sized {
    unsafe fn call(this: *mut Self) -> *mut T;
}

pub trait CallWith3Args<Args0, Args1, Args2, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2) -> Return;
}

pub trait CallWith20Args<Args0, Args1, Args10, Args11>: Sized {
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

pub trait CallWith4Args<Args0, Args1, Args2, Args3, Return>: Sized {
    unsafe fn call(this: *mut Self, args: Args0, args_2: Args1, args_3: Args2, args_4: Args3) -> Return;
}

impl<T: Copy, Return: Copy> CallSandboxed<Ptr<T>, Return> for GeneratedCode<unsafe fn(*mut T, *mut T) -> Return>
where
    Self: CallWith2ArgsI32<T, Return>,
{
    #[inline(always)]
    unsafe fn call_sandboxed(&self, args: Ptr<T>, args_2: Ptr<T>) -> Return {
        GeneratedCode::<unsafe fn(*mut T, *mut T) -> Return>::call_sandboxed_ptr(self, args, args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(f64, f64) -> f64> as CallSandboxed<f64, f64>: call_sandboxed(&self, args: f64, args_2: f64) -> f64 = Self::call_sandboxed_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(i32, i32) -> i32> as CallSandboxed<i32, i32>: call_sandboxed(&self, args: i32, args_2: i32) -> i32 = Self::call_sandboxed_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(u32, u32) -> i32> as CallSandboxed<u32, i32>: call_sandboxed(&self, args: u32, args_2: u32) -> i32 = Self::call_sandboxed_with_2_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize, isize) -> isize> as CallSandboxed<isize, isize>: call_sandboxed(&self, args: isize, args_2: isize) -> isize = Self::call_sandboxed_with_2_args);

impl<T: Copy, U: Copy> CallSandboxedI32<i32, T, U, i32> for GeneratedCode<unsafe fn(i32, T, U) -> i32>
where
    Self: CallWith3Args<i32, T, U, i32>,
{
    #[inline(always)]
    unsafe fn call_sandboxed(&self, args: i32, args_2: T, args_3: U) -> i32 {
        GeneratedCode::<unsafe fn(i32, T, U) -> i32>::call_sandboxed_with_3_args(self, args, args_2, args_3)
    }
}

impl<T: Copy, U: Copy> CallSandboxedI32<u32, T, u32, U> for GeneratedCode<unsafe fn(u32, T, u32) -> U>
where
    Self: CallWith3Args<u32, T, u32, U>,
{
    #[inline(always)]
    unsafe fn call_sandboxed(&self, args: u32, args_2: T, args_3: u32) -> U {
        GeneratedCode::<unsafe fn(u32, T, u32) -> U>::call_sandboxed_with_3_args(self, args, args_2, args_3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(isize, f64, isize) -> isize> as CallSandboxedI32<isize, f64, isize, isize>: call_sandboxed(&self, args: isize, args_2: f64, args_3: isize) -> isize = Self::call_sandboxed_with_3_args);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, i32) -> i32> as CallSandboxedI32<Ptr<rt::c_void>, Ptr<rt::c_void>, i32, i32>: call_sandboxed(&self, args: Ptr<rt::c_void>, args_2: Ptr<rt::c_void>, args_3: i32) -> i32 = Self::call_sandboxed_i32_void);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCodeVoid as CallSandboxedWith2Args<Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>, i32>: call_sandboxed(&self, args: Ptr<rt::c_void>, args_2: Ptr<rt::c_void>, args_3: Ptr<rt::c_void>, args_4: Ptr<rt::c_void>) -> i32 = Self::call_sandboxed_with_4_args_i32);
#[cfg(feature = "unittests")]
rt::forward!(GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32> as CallSandboxedI32<Ptr<rt::c_void>, Ptr<rt::c_void>, Ptr<rt::c_void>, i32>: call_sandboxed(&self, args: Ptr<rt::c_void>, args_2: Ptr<rt::c_void>, args_3: Ptr<rt::c_void>) -> i32 = Self::call_sandboxed_with_3_args_i32);

impl<T: Copy, U: Copy, V: Copy> CallSandboxedWith2Args<T, T, U, V, u32> for GeneratedCode<unsafe fn(T, T, U, V) -> u32>
where
    Self: CallWith4Args<T, T, U, V, u32>,
{
    #[inline(always)]
    unsafe fn call_sandboxed(&self, args: T, args_2: T, args_3: U, args_4: V) -> u32 {
        GeneratedCode::<unsafe fn(T, T, U, V) -> u32>::call_sandboxed_with_4_args(self, args, args_2, args_3, args_4)
    }
}

rt::forward!(GeneratedCodeUsizeUsizeU32 as CallSandboxedWith2Args<u32, usize, usize, usize, usize>: call_sandboxed(&self, args: u32, args_2: usize, args_3: usize, args_4: usize) -> usize = Self::call_sandboxed_with_4_args);

/// Allow to use {GeneratedCode<ret(arg1, arg2)>} instead of
/// {GeneratedCode<ret, arg1, arg2>}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCodeFn<T> {
    pub base: GeneratedCode<T>,
}

rt::derives!([T: Copy] GeneratedCodeFn<T>, base: GeneratedCode<T>);

pub type GeneratedCodeFn_2 = GeneratedCodeFn<unsafe fn(u32, usize, usize, usize) -> usize>;

pub type GeneratedCodeFn_3 = GeneratedCodeFn<unsafe fn(usize, usize, usize, usize, isize, *mut Ptr<usize>) -> usize>;

impl<T: Copy> GeneratedCodeFn<T> {
    /// Automatically convert from {GeneratedCode<ret, arg1, arg2>} to
    /// {GeneratedCode<ret(arg1, arg2)>}.
    #[inline]
    pub unsafe fn new(other: GeneratedCode<T>) -> Self {
        Self { base: GeneratedCode::new(other.isolate, other.fn_ptr) }
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/execution/simulator.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
