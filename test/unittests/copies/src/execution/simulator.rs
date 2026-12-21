// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    GeneratedCode, GeneratedCodeF32, GeneratedCodeF64F64, GeneratedCodeF64Isize, GeneratedCodeF64IsizeF64,
    GeneratedCodeF64IsizeIsize, GeneratedCodeF64IsizeIsize_2, GeneratedCodeF64IsizeIsize_3, GeneratedCodeF64U32,
    GeneratedCodeI16, GeneratedCodeI32Ptr, GeneratedCodeI8, GeneratedCodeIsizeF64, GeneratedCodeIsizeF64F64,
    GeneratedCodeIsizeF64Isize, GeneratedCodeIsizeIsize, GeneratedCodeIsizeIsize_2, GeneratedCodeIsizePtr,
    GeneratedCodeU32F32, GeneratedCodeU32U32, GeneratedCodeUsizePtr, GeneratedCodeUsizeU32, GeneratedCodeVoid,
    GeneratedCodeVoidVoid,
};
use rt::{Place as _, Ptr, Text as _};

impl GeneratedCode<unsafe fn(*mut i32, *mut i32) -> bool> {
    #[inline]
    pub unsafe fn from_address_bool(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i32_ptr_2(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        rt::call_machine_code::<bool, (*mut i32, *mut i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeF64F64 {
    #[inline]
    pub unsafe fn from_address_f64_f64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_f64_2(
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

impl GeneratedCode<unsafe fn(f64, f64) -> f64> {
    #[inline]
    pub unsafe fn from_address_f64_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args(this: *mut Self, args: f64, args_2: f64) -> f64 {
        rt::call_machine_code::<f64, (f64, f64)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(f64) -> f64> {
    #[inline]
    pub unsafe fn from_address_f64_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_f64(this: *mut Self, args: f64) -> f64 {
        rt::call_machine_code::<f64, (f64,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeIsizeF64 {
    #[inline]
    pub unsafe fn from_address_f64_isize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_isize_isize_f64(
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

impl GeneratedCode<unsafe fn() -> f64> {
    #[inline]
    pub unsafe fn from_address_f64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_f64(this: *mut Self) -> f64 {
        rt::call_machine_code::<f64, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn(f32, f32) -> f32> {
    #[inline]
    pub unsafe fn from_address_f32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_f32(this: *mut Self, args: f32, args_2: f32) -> f32 {
        rt::call_machine_code::<f32, (f32, f32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn() -> *mut i32> {
    #[inline]
    pub unsafe fn from_address_i32_ptr(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i32_ptr(this: *mut Self) -> *mut i32 {
        rt::call_machine_code::<*mut i32, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn(f64, f64, f64) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_f64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_3_args_2(this: *mut Self, args: f64, args_2: f64, args_3: f64) -> i32 {
        rt::call_machine_code::<i32, (f64, f64, f64)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(f32, f32, f32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_f32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_3_args(this: *mut Self, args: f32, args_2: f32, args_3: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32, f32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(f32, f32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_isolate_f32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_i32(this: *mut Self, args: f32, args_2: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(i32, i32, i32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_i32_i32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_3_args_3(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, i32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(i32, i32, u32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_u32_i32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i32_i32(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(i32, i32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_isolate_i32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_2(this: *mut Self, args: i32, args_2: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(i32, u32, i32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_i32_u32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i32_u32_i32(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, i32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(i32, u32, u32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_u32_i32_2(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i32_u32_u32(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(i32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_usize_i32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn from_buffer_i32_i32_isolate(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_with_arg_i32(this: *mut Self, args: i32) -> i32 {
        rt::call_machine_code::<i32, (i32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn(isize) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_usize_isize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_i32_2(this: *mut Self, args: isize) -> i32 {
        rt::call_machine_code::<i32, (isize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn(u32, i32, u32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_u32_u32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_u32_i32(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, i32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(u32, u32, u32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_u32_u32_2(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_3_args_i32(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(u32, u32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_isolate_u32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_3(this: *mut Self, args: u32, args_2: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(u32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_usize_u32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_i32_3(this: *mut Self, args: u32) -> i32 {
        rt::call_machine_code::<i32, (u32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn(usize) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_usize_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_usize_i32(this: *mut Self, args: usize) -> i32 {
        rt::call_machine_code::<i32, (usize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, i32) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_i32_void(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_void_2(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, i32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }

    #[inline]
    pub unsafe fn call_sandboxed_i32_void(&self, args: Ptr<rt::c_void>, args_2: Ptr<rt::c_void>, args_3: i32) -> i32 {
        Self::call_void_2(self.p().raw(), args.raw(), args_2.raw(), args_3)
    }
}

impl GeneratedCodeVoidVoid {
    #[inline]
    pub unsafe fn from_address_i32_void_void(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_5_args(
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
    pub unsafe fn call_sandboxed_with_5_args(
        &self,
        args: Ptr<rt::c_void>,
        args_2: Ptr<rt::c_void>,
        args_3: Ptr<rt::c_void>,
        args_4: Ptr<rt::c_void>,
        args_5: Ptr<rt::c_void>,
    ) -> i32 {
        Self::call_with_5_args(self.p().raw(), args.raw(), args_2.raw(), args_3.raw(), args_4.raw(), args_5.raw())
    }
}

impl GeneratedCodeVoid {
    #[inline]
    pub unsafe fn from_address_i32_void_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_4_args_i32(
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

    #[inline]
    pub unsafe fn call_sandboxed_with_4_args_i32(
        &self,
        args: Ptr<rt::c_void>,
        args_2: Ptr<rt::c_void>,
        args_3: Ptr<rt::c_void>,
        args_4: Ptr<rt::c_void>,
    ) -> i32 {
        Self::call_with_4_args_i32(self.p().raw(), args.raw(), args_2.raw(), args_3.raw(), args_4.raw())
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_void_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_3_args_i32_2(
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

    #[inline]
    pub unsafe fn call_sandboxed_with_3_args_i32(
        &self,
        args: Ptr<rt::c_void>,
        args_2: Ptr<rt::c_void>,
        args_3: Ptr<rt::c_void>,
    ) -> i32 {
        Self::call_with_3_args_i32_2(self.p().raw(), args.raw(), args_2.raw(), args_3.raw())
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_isolate_void(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_i32_3(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void) -> i32> {
    #[inline]
    pub unsafe fn from_address_i32_usize_void(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_i32_4(this: *mut Self, args: *mut rt::c_void) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr), (args,))
    }

    #[inline]
    pub unsafe fn call_sandboxed_with_arg_i32(&self, args: Ptr<rt::c_void>) -> i32 {
        Self::call_with_arg_i32_4(self.p().raw(), args.raw())
    }
}

impl GeneratedCodeF64IsizeF64 {
    #[inline]
    pub unsafe fn from_address_isize_f64_f64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_20_args(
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
    pub unsafe fn from_address_isize_f64_isize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_f64_f64(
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
    pub unsafe fn from_address_isize_f64_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_10_args(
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

impl GeneratedCodeIsizeF64F64 {
    #[inline]
    pub unsafe fn from_address_isize_f64_f64_2(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_f64_isize(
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

impl GeneratedCodeF64IsizeIsize_2 {
    #[inline]
    pub unsafe fn from_address_isize_isize_f64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_isize_f64_f64(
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

impl GeneratedCodeF64IsizeIsize_3 {
    #[inline]
    pub unsafe fn from_address_isize_isize_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_isize_f64_isize(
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
    pub unsafe fn call_sandboxed_isize(
        &self,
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
        Self::call_isize_f64_isize(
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
        )
    }
}

impl GeneratedCode<unsafe fn(isize, f64, isize) -> isize> {
    #[inline]
    pub unsafe fn from_address_isize_isize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_isize_2(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        rt::call_machine_code::<isize, (isize, f64, isize)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCodeIsizeF64Isize {
    #[inline]
    pub unsafe fn from_address_isize_isize_f64_2(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_isize_isize_isize(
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

impl GeneratedCodeIsizeIsize {
    #[inline]
    pub unsafe fn from_address_isize_isize_isize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_20_args_2(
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

impl GeneratedCodeIsizeIsize_2 {
    #[inline]
    pub unsafe fn from_address_isize_isize_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_10_args_2(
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

impl GeneratedCode<unsafe fn(isize, isize) -> isize> {
    #[inline]
    pub unsafe fn from_address_isize_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_isize(this: *mut Self, args: isize, args_2: isize) -> isize {
        rt::call_machine_code::<isize, (isize, isize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(isize) -> isize> {
    #[inline]
    pub unsafe fn from_address_isize_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_isize(this: *mut Self, args: isize) -> isize {
        rt::call_machine_code::<isize, (isize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn() -> isize> {
    #[inline]
    pub unsafe fn from_address_isize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn from_buffer_isolate_isize(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_isize(this: *mut Self) -> isize {
        rt::call_machine_code::<isize, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn() -> i16> {
    #[inline]
    pub unsafe fn from_address_i16(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i16(this: *mut Self) -> i16 {
        rt::call_machine_code::<i16, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn() -> i8> {
    #[inline]
    pub unsafe fn from_address_i8(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_i8(this: *mut Self) -> i8 { rt::call_machine_code::<i8, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCode<unsafe fn() -> u8> {
    #[inline]
    pub unsafe fn from_address_u8(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_u8(this: *mut Self) -> u8 { rt::call_machine_code::<u8, ()>(rt::fn_address((*this).fn_ptr), ()) }
}

impl GeneratedCodeF64U32 {
    #[inline]
    pub unsafe fn from_address_u32_f64_f64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_4_args_2(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (f64, f64, f64, f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode<unsafe fn(f64) -> u32> {
    #[inline]
    pub unsafe fn from_address_u32_f64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_u32(this: *mut Self, args: f64) -> u32 {
        rt::call_machine_code::<u32, (f64,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeF32 {
    #[inline]
    pub unsafe fn from_address_u32_f32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_4_args(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        rt::call_machine_code::<u32, (f32, f32, f32, f32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeU32F32 {
    #[inline]
    pub unsafe fn from_address_u32_f64_u32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_u32_u32(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, f32, f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCodeU32U32 {
    #[inline]
    pub unsafe fn from_address_u32_u32_2(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_4_args_3(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32, u32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode<unsafe fn(u32, u32, u32) -> u32> {
    #[inline]
    pub unsafe fn from_address_u32_isolate_2(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_3_args_u32(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr), (args, args_2, args_3))
    }
}

impl GeneratedCode<unsafe fn(u32) -> u32> {
    #[inline]
    pub unsafe fn from_address_u32_u32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_u32_2(this: *mut Self, args: u32) -> u32 {
        rt::call_machine_code::<u32, (u32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCodeUsizeU32 {
    #[inline]
    pub unsafe fn from_address_u32_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_usize_usize_u32(
        this: *mut Self,
        args: usize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
    ) -> u32 {
        rt::call_machine_code::<u32, (usize, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode<unsafe fn() -> u32> {
    #[inline]
    pub unsafe fn from_address_u32_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_u32(this: *mut Self) -> u32 {
        rt::call_machine_code::<u32, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn(i32) -> usize> {
    #[inline]
    pub unsafe fn from_address_usize_i32(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_usize(this: *mut Self, args: i32) -> usize {
        rt::call_machine_code::<usize, (i32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn(usize) -> usize> {
    #[inline]
    pub unsafe fn from_address_usize_usize_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn from_buffer_usize(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_usize_usize(this: *mut Self, args: usize) -> usize {
        rt::call_machine_code::<usize, (usize,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn() -> usize> {
    #[inline]
    pub unsafe fn from_address_usize_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_usize(this: *mut Self) -> usize {
        rt::call_machine_code::<usize, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn() -> u16> {
    #[inline]
    pub unsafe fn from_address_u16(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_u16(this: *mut Self) -> u16 {
        rt::call_machine_code::<u16, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn() -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn from_address_void_ptr(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_void_ptr(this: *mut Self) -> *mut rt::c_void {
        rt::call_machine_code::<*mut rt::c_void, ()>(rt::fn_address((*this).fn_ptr), ())
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)> {
    #[inline]
    pub unsafe fn from_address_void_void_void(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_4_args_void(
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
    pub unsafe fn call_sandboxed_with_4_args_void(
        &self,
        args: Ptr<rt::c_void>,
        args_2: Ptr<rt::c_void>,
        args_3: Ptr<rt::c_void>,
        args_4: Ptr<rt::c_void>,
    ) {
        Self::call_with_4_args_void(self.p().raw(), args.raw(), args_2.raw(), args_3.raw(), args_4.raw());
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)> {
    #[inline]
    pub unsafe fn from_address_void_void_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_3_args_void(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }

    #[inline]
    pub unsafe fn call_sandboxed_with_3_args_void(
        &self,
        args: Ptr<rt::c_void>,
        args_2: Ptr<rt::c_void>,
        args_3: Ptr<rt::c_void>,
    ) {
        Self::call_with_3_args_void(self.p().raw(), args.raw(), args_2.raw(), args_3.raw());
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void, *mut rt::c_void)> {
    #[inline]
    pub unsafe fn from_address_void_isolate(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_void(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }

    #[inline]
    pub unsafe fn call_sandboxed_with_2_args_2(&self, args: Ptr<rt::c_void>, args_2: Ptr<rt::c_void>) {
        Self::call_with_2_args_void(self.p().raw(), args.raw(), args_2.raw());
    }
}

impl GeneratedCode<unsafe fn(*mut rt::c_void)> {
    #[inline]
    pub unsafe fn from_address_void_usize(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn call_with_arg_void_2(this: *mut Self, args: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr), (args,))
    }

    #[inline]
    pub unsafe fn call_sandboxed_with_arg_void(&self, args: Ptr<rt::c_void>) {
        Self::call_with_arg_void_2(self.p().raw(), args.raw());
    }
}

impl GeneratedCode<unsafe fn()> {
    #[inline]
    pub unsafe fn from_address_void(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn from_buffer_isolate_void(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_void(this: *mut Self) { rt::call_machine_code::<(), ()>(rt::fn_address((*this).fn_ptr), ()) }

    #[inline]
    pub unsafe fn call_sandboxed_void(&self) { Self::call_void(self.p().raw()); }
}

impl GeneratedCode<unsafe fn(*mut f64, *mut f64, *mut f64) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_f64_f64_f64(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_f64_ptr_f64_f64(this: *mut Self, args: *mut f64, args_2: *mut f64, args_3: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64, *mut f64)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode<unsafe fn(*mut f64, *mut f64) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_f64_f64_isolate(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_f64_ptr_f64(this: *mut Self, args: *mut f64, args_2: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut f64, *mut u16) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_f64_u16(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_f64_ptr_u16(this: *mut Self, args: *mut f64, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut u16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut f32, *mut f32, *mut f32) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_f32_f32_f32(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_f32_f32_f32(this: *mut Self, args: *mut f32, args_2: *mut f32, args_3: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32, *mut f32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode<unsafe fn(*mut f32, *mut f32) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_f32_f32_isolate(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_f32_f32(this: *mut Self, args: *mut f32, args_2: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut f32, *mut i32) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_f32_i32(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_f32_i32(this: *mut Self, args: *mut f32, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI32Ptr {
    #[inline]
    pub unsafe fn from_buffer_i32_i32_i32(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_i32_i32_ptr(
        this: *mut Self,
        args: i32,
        args_2: *mut i32,
        args_3: *mut i32,
        args_4: *mut i32,
    ) -> i32 {
        rt::call_machine_code::<i32, (i32, *mut i32, *mut i32, *mut i32)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode<unsafe fn(*mut isize, *mut isize) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_isize_ptr_2(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_isize_ptr(this: *mut Self, args: *mut isize, args_2: *mut isize) -> i32 {
        rt::call_machine_code::<i32, (*mut isize, *mut isize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeIsizePtr {
    #[inline]
    pub unsafe fn from_buffer_isize_ptr(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_isize_isize_ptr(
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

impl GeneratedCode<unsafe fn(isize, isize) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_isize(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_i32_2(this: *mut Self, args: isize, args_2: isize) -> i32 {
        rt::call_machine_code::<i32, (isize, isize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut i16, *mut i32) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_i16_ptr(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_i16_ptr(this: *mut Self, args: *mut i16, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut i16, *mut i32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI16 {
    #[inline]
    pub unsafe fn from_buffer_i16(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_i16_2(this: *mut Self, args: i16, args_2: *mut i16, args_3: *mut i16, args_4: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (i16, *mut i16, *mut i16, *mut i16)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode<unsafe fn(*mut i8, *mut i16) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_i8_ptr_i16(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_i8_ptr_i16(this: *mut Self, args: *mut i8, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut i8, *mut i8, *mut i16) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_i8_ptr_i8_i16(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_i8_ptr_i8_i16(this: *mut Self, args: *mut i8, args_2: *mut i8, args_3: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8, *mut i16)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode<unsafe fn(*mut i8, *mut i8) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_i8_ptr_i8_isolate(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_i8_ptr_i8_i8(this: *mut Self, args: *mut i8, args_2: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeI8 {
    #[inline]
    pub unsafe fn from_buffer_i8(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_i8_2(this: *mut Self, args: i8, args_2: *mut i8, args_3: *mut i8, args_4: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (i8, *mut i8, *mut i8, *mut i8)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode<unsafe fn(*mut u8, *mut u16) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_u8(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_u8_2(this: *mut Self, args: *mut u8, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u8, *mut u16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCodeUsizePtr {
    #[inline]
    pub unsafe fn from_buffer_usize_ptr_usize(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_with_4_args_4(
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

impl GeneratedCode<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_usize_ptr_isolate(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_with_3_args_4(this: *mut Self, args: *mut usize, args_2: *mut usize, args_3: *mut usize) -> i32 {
        rt::call_machine_code::<i32, (*mut usize, *mut usize, *mut usize)>(
            rt::fn_address((*this).fn_ptr),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode<unsafe fn(*mut u16, *mut i16) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_u16_i16(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_u16_i16(this: *mut Self, args: *mut u16, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut i16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut u16, *mut u32) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_u16_u32(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_u16_u32(this: *mut Self, args: *mut u16, args_2: *mut u32) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut u16, *mut u16) -> i32> {
    #[inline]
    pub unsafe fn from_buffer_u16_u16(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_u16_u16(this: *mut Self, args: *mut u16, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u16)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn() -> i32> {
    #[inline]
    pub unsafe fn from_buffer_isolate_i32(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode<unsafe fn(*mut usize, *mut usize) -> usize> {
    #[inline]
    pub unsafe fn from_buffer_usize_ptr_u8(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_with_2_args_4(this: *mut Self, args: *mut usize, args_2: *mut usize) -> usize {
        rt::call_machine_code::<usize, (*mut usize, *mut usize)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(*mut u16) -> u16> {
    #[inline]
    pub unsafe fn from_buffer_u16_isolate(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_u16_2(this: *mut Self, args: *mut u16) -> u16 {
        rt::call_machine_code::<u16, (*mut u16,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}

impl GeneratedCode<unsafe fn(*const u32, *mut u32)> {
    #[inline]
    pub unsafe fn from_buffer_u32(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_u32_ptr(this: *mut Self, args: *const u32, args_2: *mut u32) {
        rt::call_machine_code::<(), (*const u32, *mut u32)>(rt::fn_address((*this).fn_ptr), (args, args_2))
    }
}

impl GeneratedCode<unsafe fn(i32)> {
    #[inline]
    pub unsafe fn from_buffer_i32_void(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate: isolate.into(), fn_ptr: rt::fn_from_word(buffer as usize) }
    }

    #[inline]
    pub unsafe fn call_with_arg_void(this: *mut Self, args: i32) {
        rt::call_machine_code::<(), (i32,)>(rt::fn_address((*this).fn_ptr), (args,))
    }
}
