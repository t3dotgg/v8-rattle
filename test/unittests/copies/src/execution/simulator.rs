// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::src::execution::simulator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    GeneratedCodeF32F32, GeneratedCodeF32I32, GeneratedCodeF32I32F32, GeneratedCodeF32PtrF32,
    GeneratedCodeF32PtrF32F32, GeneratedCodeF32PtrI32, GeneratedCodeF32U32, GeneratedCodeF64F64,
    GeneratedCodeF64F64F64, GeneratedCodeF64F64F64_2, GeneratedCodeF64I32, GeneratedCodeF64Isize,
    GeneratedCodeF64IsizeF64, GeneratedCodeF64IsizeF64_2, GeneratedCodeF64IsizeIsize, GeneratedCodeF64PtrF64,
    GeneratedCodeF64PtrF64F64, GeneratedCodeF64PtrU16, GeneratedCodeF64U32, GeneratedCodeI16, GeneratedCodeI16Ptr,
    GeneratedCodeI32I32, GeneratedCodeI32I32I32, GeneratedCodeI32I32Ptr, GeneratedCodeI32I32U32, GeneratedCodeI32I32_2,
    GeneratedCodeI32Ptr, GeneratedCodeI32U32I32, GeneratedCodeI32U32U32, GeneratedCodeI32Void, GeneratedCodeI8,
    GeneratedCodeI8PtrI16, GeneratedCodeI8PtrI8, GeneratedCodeI8PtrI8I16, GeneratedCodeIsizeF64,
    GeneratedCodeIsizeIsizeF64, GeneratedCodeIsizeIsizeI32, GeneratedCodeIsizeIsizeIsize,
    GeneratedCodeIsizeIsizeIsize_2, GeneratedCodeIsizeIsizeIsize_3, GeneratedCodeIsizeIsizeIsize_4,
    GeneratedCodeIsizeIsizePtr, GeneratedCodeIsizePtr, GeneratedCodeIsize_2, GeneratedCodeU16I16, GeneratedCodeU16U16,
    GeneratedCodeU16U32, GeneratedCodeU32, GeneratedCodeU32I32, GeneratedCodeU32Ptr, GeneratedCodeU32U32,
    GeneratedCodeU32U32F32, GeneratedCodeU32U32U32, GeneratedCodeU32U32U32_2, GeneratedCodeU32U32U32_3,
    GeneratedCodeU8, GeneratedCodeUsize, GeneratedCodeUsizePtrI32, GeneratedCodeUsizePtrI32Usize,
    GeneratedCodeUsizePtrUsize, GeneratedCodeUsizeUsizeU32, GeneratedCodeVoidI32, GeneratedCodeVoidI32_2,
    GeneratedCodeVoidVoid, GeneratedCodeVoidVoidI32_2, GeneratedCodeVoidVoidVoid, GeneratedCodeVoidVoidVoid_2,
    GeneratedCodeVoidVoid_2, GeneratedCode_3, GeneratedCode_4,
};

/// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
/// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCodeVoidVoidI32 {
    pub isolate: *mut Isolate,
    pub fn_ptr:
        Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCodeIsizeF64F64 {
    pub isolate: *mut Isolate,
    pub fn_ptr: Option<unsafe fn(isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize) -> isize>,
}

impl GeneratedCodeI32Ptr {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        rt::call_machine_code::<bool, (*mut i32, *mut i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeF64F64F64 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<f64, (f64, f64, f64, f64, f64, f64, f64, f64, f64, isize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCodeF64F64F64_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f64, args_2: f64) -> f64 {
        rt::call_machine_code::<f64, (f64, f64)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeF64F64 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f64) -> f64 {
        rt::call_machine_code::<f64, (f64,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeIsizeIsizeF64 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<f64, (isize, isize, isize, isize, isize, isize, isize, isize, isize, f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCode_3<f64> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> f64 { rt::call_machine_code::<f64, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCodeF32F32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f32, args_2: f32) -> f32 {
        rt::call_machine_code::<f32, (f32, f32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode_3<*mut i32> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut i32 {
        rt::call_machine_code::<*mut i32, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCodeF64I32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f64, args_2: f64, args_3: f64) -> i32 {
        rt::call_machine_code::<i32, (f64, f64, f64)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeF32I32F32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f32, args_2: f32, args_3: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32, f32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeF32I32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f32, args_2: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI32I32I32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, i32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeI32I32U32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeI32I32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32, args_2: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI32U32I32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, i32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeI32U32U32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeI32I32_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32) -> i32 {
        rt::call_machine_code::<i32, (i32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode_4<i32, isize> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: isize) -> i32 {
        rt::call_machine_code::<i32, (isize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeU32I32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, i32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeU32U32U32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeU32U32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32, args_2: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode_4<i32, u32> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32) -> i32 {
        rt::call_machine_code::<i32, (u32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode_4<i32, usize> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: usize) -> i32 {
        rt::call_machine_code::<i32, (usize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeVoidI32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, i32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCodeVoidVoidI32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<
            i32,
            (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void),
        >(rt::fn_address((*this).fn_ptr), (args, args_2, args_3, args_4, args_5))
    }

    #[inline]
    pub unsafe fn call_sandboxed(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        Self::call(this, args, args_2, args_3, args_4, args_5)
    }
}

impl simulator::GeneratedCodeVoidVoidI32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeVoidVoidI32_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCodeVoidI32_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode_4<i32, *mut rt::c_void> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut rt::c_void) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeF64IsizeF64 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<
            isize,
            (f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64),
        >(
            rt::fn_address((*this).fn_ptr),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCodeF64IsizeIsize {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<
            isize,
            (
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
            ),
        >(
            rt::fn_address((*this).fn_ptr),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCodeF64Isize {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<isize, (f64, f64, f64, f64, f64, f64, f64, f64, f64, f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCodeF64IsizeF64_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<
            isize,
            (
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
            ),
        >(
            rt::fn_address((*this).fn_ptr),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl simulator::GeneratedCodeIsizeF64F64 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<
            isize,
            (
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
            ),
        >(
            rt::fn_address((*this).fn_ptr),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCodeIsizeF64F64 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
    ) -> isize {
        rt::call_machine_code::<isize, (isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11),
        )
    }

    #[inline]
    pub unsafe fn call_sandboxed(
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
    ) -> isize {
        Self::call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }
}

impl GeneratedCodeIsizeF64 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        rt::call_machine_code::<isize, (isize, f64, isize)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeIsizeIsizeIsize {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<
            isize,
            (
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
            ),
        >(
            rt::fn_address((*this).fn_ptr),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCodeIsizeIsizeIsize_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<
            isize,
            (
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
            ),
        >(
            rt::fn_address((*this).fn_ptr),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCodeIsizeIsizeIsize_3 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call(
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
        rt::call_machine_code::<isize, (isize, isize, isize, isize, isize, isize, isize, isize, isize, isize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCodeIsizeIsizeIsize_4 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: isize, args_2: isize) -> isize {
        rt::call_machine_code::<isize, (isize, isize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeIsize_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: isize) -> isize {
        rt::call_machine_code::<isize, (isize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode_3<isize> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> isize {
        rt::call_machine_code::<isize, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode_3<i16> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> i16 { rt::call_machine_code::<i16, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCode_3<i8> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> i8 { rt::call_machine_code::<i8, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCode_3<u8> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u8 { rt::call_machine_code::<u8, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCodeF64U32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (f64, f64, f64, f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_4<u32, f64> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f64) -> u32 {
        rt::call_machine_code::<u32, (f64,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeF32U32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        rt::call_machine_code::<u32, (f32, f32, f32, f32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeU32U32F32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, f32, f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeU32U32U32_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32, u32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeU32U32U32_3 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeU32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: u32) -> u32 {
        rt::call_machine_code::<u32, (u32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeUsizeUsizeU32 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: usize, args_2: usize, args_3: usize, args_4: usize) -> u32 {
        rt::call_machine_code::<u32, (usize, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_3<u32> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u32 { rt::call_machine_code::<u32, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCode_4<usize, i32> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32) -> usize {
        rt::call_machine_code::<usize, (i32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeUsize {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: usize) -> usize {
        rt::call_machine_code::<usize, (usize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode_3<usize> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize {
        rt::call_machine_code::<usize, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode_3<u16> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> u16 { rt::call_machine_code::<u16, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCode_3<*mut rt::c_void> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> *mut rt::c_void {
        rt::call_machine_code::<*mut rt::c_void, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCodeVoidVoidVoid {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn call_sandboxed_void(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        Self::call(this, args, args_2, args_3, args_4);
    }
}

impl GeneratedCodeVoidVoidVoid_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }

    #[inline]
    pub unsafe fn call_sandboxed_void(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        Self::call(this, args, args_2, args_3);
    }
}

impl GeneratedCodeVoidVoid {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }

    #[inline]
    pub unsafe fn call_sandboxed_void(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        Self::call(this, args, args_2);
    }
}

impl GeneratedCodeVoidVoid_2 {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr), (args,))
    }

    #[inline]
    pub unsafe fn call_sandboxed_void(this: *mut Self, args: *mut rt::c_void) { Self::call(this, args); }
}

impl GeneratedCode_3<(), unsafe fn()> {
    #[inline]
    pub unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) { rt::call_machine_code::<(), ()>(rt::fn_address((*this).fn_ptr), ()) }

    #[inline]
    pub unsafe fn call_sandboxed_void(this: *mut Self) { Self::call(this); }
}

impl GeneratedCodeF64PtrF64F64 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut f64, args_2: *mut f64, args_3: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64, *mut f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCodeF64PtrF64 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut f64, args_2: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeF64PtrU16 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut f64, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut u16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeF32PtrF32F32 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut f32, args_2: *mut f32, args_3: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32, *mut f32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCodeF32PtrF32 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut f32, args_2: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeF32PtrI32 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut f32, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI32I32Ptr {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32, args_2: *mut i32, args_3: *mut i32, args_4: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (i32, *mut i32, *mut i32, *mut i32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeIsizePtr {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut isize, args_2: *mut isize) -> i32 {
        rt::call_machine_code::<i32, (*mut isize, *mut isize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeIsizeIsizePtr {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: isize,
        args_2: *mut isize,
        args_3: *mut isize,
        args_4: *mut isize,
    ) -> i32 {
        rt::call_machine_code::<i32, (isize, *mut isize, *mut isize, *mut isize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeIsizeIsizeI32 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: isize, args_2: isize) -> i32 {
        rt::call_machine_code::<i32, (isize, isize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI16Ptr {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut i16, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut i16, *mut i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI16 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i16, args_2: *mut i16, args_3: *mut i16, args_4: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (i16, *mut i16, *mut i16, *mut i16)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeI8PtrI16 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut i8, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI8PtrI8I16 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut i8, args_2: *mut i8, args_3: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8, *mut i16)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCodeI8PtrI8 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut i8, args_2: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI8 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i8, args_2: *mut i8, args_3: *mut i8, args_4: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (i8, *mut i8, *mut i8, *mut i8)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeU8 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut u8, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u8, *mut u16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeUsizePtrI32Usize {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut usize,
        args_3: *mut usize,
        args_4: *mut usize,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut usize, *mut usize, *mut usize, *mut usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeUsizePtrI32 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut usize, args_2: *mut usize, args_3: *mut usize) -> i32 {
        rt::call_machine_code::<i32, (*mut usize, *mut usize, *mut usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCodeU16I16 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut u16, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut i16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeU16U32 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut u16, args_2: *mut u32) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeU16U16 {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut u16, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode_3<i32> {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }
}

impl GeneratedCodeUsizePtrUsize {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut usize, args_2: *mut usize) -> usize {
        rt::call_machine_code::<usize, (*mut usize, *mut usize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode_4<u16, *mut u16> {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut u16) -> u16 {
        rt::call_machine_code::<u16, (*mut u16,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeU32Ptr {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: *const u32, args_2: *mut u32) {
        rt::call_machine_code::<(), (*const u32, *mut u32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI32Void {
    #[inline]
    pub unsafe fn from_buffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call(this: *mut Self, args: i32) {
        rt::call_machine_code::<(), (i32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}
