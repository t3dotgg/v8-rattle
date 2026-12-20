// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    GeneratedCode_bool_i32_ptr_i32_ptr, GeneratedCode_f32_f32_f32, GeneratedCode_f64_f64, GeneratedCode_f64_f64_f64,
    GeneratedCode_f64_f64_f64_f64_3298, GeneratedCode_f64_isize_isize_8731, GeneratedCode_i32_f32_f32,
    GeneratedCode_i32_f32_f32_f32, GeneratedCode_i32_f32_ptr_f32_ptr, GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr,
    GeneratedCode_i32_f32_ptr_i32_ptr, GeneratedCode_i32_f64_f64_f64, GeneratedCode_i32_f64_ptr_f64_ptr,
    GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr, GeneratedCode_i32_f64_ptr_u16_ptr,
    GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr, GeneratedCode_i32_i16_ptr_i32_ptr, GeneratedCode_i32_i32,
    GeneratedCode_i32_i32_i32, GeneratedCode_i32_i32_i32_i32, GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr,
    GeneratedCode_i32_i32_i32_u32, GeneratedCode_i32_i32_u32_i32, GeneratedCode_i32_i32_u32_u32,
    GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr, GeneratedCode_i32_i8_ptr_i16_ptr, GeneratedCode_i32_i8_ptr_i8_ptr,
    GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr, GeneratedCode_i32_isize, GeneratedCode_i32_isize_4703,
    GeneratedCode_i32_isize_isize, GeneratedCode_i32_isize_ptr_isize_ptr, GeneratedCode_i32_u16_ptr_i16_ptr,
    GeneratedCode_i32_u16_ptr_u16_ptr, GeneratedCode_i32_u16_ptr_u32_ptr, GeneratedCode_i32_u32,
    GeneratedCode_i32_u32_i32_u32, GeneratedCode_i32_u32_u32, GeneratedCode_i32_u32_u32_u32,
    GeneratedCode_i32_u8_ptr_u16_ptr, GeneratedCode_i32_usize, GeneratedCode_i32_usize_ptr_37c0,
    GeneratedCode_i32_usize_ptr_d7e2, GeneratedCode_i32_void_ptr, GeneratedCode_i32_void_ptr_3196,
    GeneratedCode_i32_void_ptr_void_ptr, GeneratedCode_i32_void_ptr_void_ptr_i32,
    GeneratedCode_i32_void_ptr_void_ptr_void_ptr, GeneratedCode_isize_f64_f64_0eb3, GeneratedCode_isize_f64_f64_83b9,
    GeneratedCode_isize_f64_f64_eb14, GeneratedCode_isize_f64_isize_e13c, GeneratedCode_isize_isize,
    GeneratedCode_isize_isize_a07f, GeneratedCode_isize_isize_bd22, GeneratedCode_isize_isize_c73c,
    GeneratedCode_isize_isize_f64_a5f0, GeneratedCode_isize_isize_f64_isize, GeneratedCode_isize_isize_isize,
    GeneratedCode_u16_u16_ptr, GeneratedCode_u32_f32_f32_f32_f32, GeneratedCode_u32_f64,
    GeneratedCode_u32_f64_f64_f64_f64, GeneratedCode_u32_u32, GeneratedCode_u32_u32_u32_f32_f64,
    GeneratedCode_u32_u32_u32_u32, GeneratedCode_u32_u32_u32_u32_u32, GeneratedCode_u32_usize_usize_usize_usize,
    GeneratedCode_usize_i32, GeneratedCode_usize_usize, GeneratedCode_usize_usize_ptr_usize_ptr,
    GeneratedCode_void_const_u32_ptr_u32_ptr, GeneratedCode_void_i32, GeneratedCode_void_void_ptr,
    GeneratedCode_void_void_ptr_8696, GeneratedCode_void_void_ptr_void_ptr,
    GeneratedCode_void_void_ptr_void_ptr_void_ptr, internal_GeneratedCode_f6563,
};
use crate::src::objects::code::Code;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};

/// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
/// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_void_ptr_d663 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_:
        Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_f64_c577 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize) -> isize>,
}

impl GeneratedCode_bool_i32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_14695(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i32_ptr(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        rt::call_machine_code::<bool, (*mut i32, *mut i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }

    #[inline]
    pub unsafe fn CallSandboxed_i32_ptr(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        Self::Call_i32_ptr(this, args, args_2)
    }
}

impl GeneratedCode_f64_f64_f64_f64_3298 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_cf018(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize(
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
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize(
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
        Self::Call_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl GeneratedCode_f64_f64_f64 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_0f9d9(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f64(this: *mut Self, args: f64, args_2: f64) -> f64 {
        rt::call_machine_code::<f64, (f64, f64)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }

    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: f64, args_2: f64) -> f64 { Self::Call_f64(this, args, args_2) }
}

impl GeneratedCode_f64_f64 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_638ac(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_f64_e66a2(this: *mut Self, args: f64) -> f64 {
        rt::call_machine_code::<f64, (f64,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: f64) -> f64 { Self::internal_Call_f64_e66a2(this, args) }
}

impl GeneratedCode_f64_isize_isize_8731 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_e2ae3(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_24ee8(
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
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_f7e1b(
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
        Self::internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_24ee8(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl internal_GeneratedCode_f6563<f64, unsafe fn() -> f64> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_50195(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_eba75(this: *mut Self) -> f64 {
        rt::call_machine_code::<f64, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_98d59(this: *mut Self) -> f64 { Self::internal_Call_eba75(this) }
}

impl GeneratedCode_f32_f32_f32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_3684e(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_a8015(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_3684e(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn internal_Call_f32_f32_91499(this: *mut Self, args: f32, args_2: f32) -> f32 {
        rt::call_machine_code::<f32, (f32, f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl internal_GeneratedCode_f6563<*mut i32, unsafe fn() -> *mut i32> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_48f43(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_be8ff(this: *mut Self) -> *mut i32 {
        rt::call_machine_code::<*mut i32, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_57d3f(this: *mut Self) -> *mut i32 { Self::internal_Call_be8ff(this) }
}

impl GeneratedCode_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_bc69c(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_8aba7(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_bc69c(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn Call_f64(this: *mut Self, args: f64, args_2: f64, args_3: f64) -> i32 {
        rt::call_machine_code::<i32, (f64, f64, f64)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_91ce9(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_ba543(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_91ce9(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f32, args_2: f32, args_3: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32, f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_f32_f32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_2be74(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_1302f(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_2be74(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn internal_Call_f32_f32_85934(this: *mut Self, args: f32, args_2: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_4e0e6(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i32_i32_i32(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        Self::Call_i32_i32_i32(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32_i32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_36a21(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i32_i32_u32(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn CallSandboxed_i32_i32_u32(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        Self::Call_i32_i32_u32(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32_i32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_c7ba3(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i32(this: *mut Self, args: i32, args_2: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }

    #[inline]
    pub unsafe fn CallSandboxed_i32(this: *mut Self, args: i32, args_2: i32) -> i32 {
        Self::Call_i32(this, args, args_2)
    }
}

impl GeneratedCode_i32_i32_u32_i32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_72454(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i32_u32_i32(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn CallSandboxed_i32_u32_i32(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        Self::Call_i32_u32_i32(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32_u32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_79c5c(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i32_u32_u32(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn CallSandboxed_i32_u32_u32(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        Self::Call_i32_u32_u32(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_fca20(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_63487(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_i32_dfc49(this: *mut Self, args: i32) -> i32 {
        rt::call_machine_code::<i32, (i32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_i32_ba9f0(this: *mut Self, args: i32) -> i32 {
        Self::internal_Call_i32_dfc49(this, args)
    }
}

impl GeneratedCode_i32_isize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_7c671(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_d62c1(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_7c671(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn internal_Call_isize_70ad3(this: *mut Self, args: isize) -> i32 {
        rt::call_machine_code::<i32, (isize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_isize_9da92(this: *mut Self, args: isize) -> i32 {
        Self::internal_Call_isize_70ad3(this, args)
    }
}

impl GeneratedCode_i32_u32_i32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_7dcc8(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u32_i32_u32(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, i32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn CallSandboxed_u32_i32_u32(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        Self::Call_u32_i32_u32(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_u32_u32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_716e3(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_u32_u32_u32_d2cbe(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_u32_u32_u32_d57d0(
        this: *mut Self,
        args: u32,
        args_2: u32,
        args_3: u32,
    ) -> i32 {
        Self::internal_Call_u32_u32_u32_d2cbe(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_u32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_b364f(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u32(this: *mut Self, args: u32, args_2: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }

    #[inline]
    pub unsafe fn CallSandboxed_u32(this: *mut Self, args: u32, args_2: u32) -> i32 {
        Self::Call_u32(this, args, args_2)
    }
}

impl GeneratedCode_i32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_51c9b(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_u32_3eba8(this: *mut Self, args: u32) -> i32 {
        rt::call_machine_code::<i32, (u32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_u32_04d97(this: *mut Self, args: u32) -> i32 {
        Self::internal_Call_u32_3eba8(this, args)
    }
}

impl GeneratedCode_i32_usize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_14be6(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_usize_ace11(this: *mut Self, args: usize) -> i32 {
        rt::call_machine_code::<i32, (usize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_usize_45cc7(this: *mut Self, args: usize) -> i32 {
        Self::internal_Call_usize_ace11(this, args)
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_i32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_8ce90(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_void_ptr_void_ptr_i32(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: i32,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, i32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_void_ptr_void_ptr_i32(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: i32,
    ) -> i32 {
        Self::Call_void_ptr_void_ptr_i32(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_void_ptr_d663 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call(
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
        >(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3, args_4, args_5))
    }

    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        Self::Call(this, args, args_2, args_3, args_4, args_5)
    }
}

impl GeneratedCode_i32_void_ptr_3196 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_57dd1(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_void_ptr_void_ptr_void_ptr_523fe(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_void_ptr_void_ptr_void_ptr_85725(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) -> i32 {
        Self::internal_Call_void_ptr_void_ptr_void_ptr_void_ptr_523fe(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_2c92c(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_void_ptr_void_ptr_97777(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_void_ptr_void_ptr_e059c(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) -> i32 {
        Self::internal_Call_void_ptr_void_ptr_void_ptr_97777(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_1c85c(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_void_ptr_0cab9(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_void_ptr_f99fd(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
    ) -> i32 {
        Self::internal_Call_void_ptr_void_ptr_0cab9(this, args, args_2)
    }
}

impl GeneratedCode_i32_void_ptr {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_502c9(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_eefa5(this: *mut Self, args: *mut rt::c_void) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_b0dd7(this: *mut Self, args: *mut rt::c_void) -> i32 {
        Self::internal_Call_void_ptr_eefa5(this, args)
    }
}

impl GeneratedCode_isize_f64_f64_83b9 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_3c08d(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call(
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
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed(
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
        Self::Call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_f64_f64_eb14 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_fec3c(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize_i(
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
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_f64_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize_i(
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
        Self::Call_f64_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize_i(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_f64_f64_0eb3 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_f44bb(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call(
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
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed(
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
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

impl GeneratedCode_isize_f64_isize_e13c {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_8343e(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call_f64_isize_f64_isize_f64_isize_f64_isize_f64_isi(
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
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_f64_isize_f64_isize_f64_isize_f64_isize_f64_isi(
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
        Self::Call_f64_isize_f64_isize_f64_isize_f64_isize_f64_isi(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_f64_a5f0 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_b4e0f(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call_isize_f64_isize_f64_isize_f64_isize_f64_isize_f(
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
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_isize_f64_isize_f64_isize_f64_isize_f64_isize_f(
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
        Self::Call_isize_f64_isize_f64_isize_f64_isize_f64_isize_f(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_f64_c577 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn Call(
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
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed(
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
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }
}

impl GeneratedCode_isize_isize_f64_isize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_afcd6(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_isize(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        rt::call_machine_code::<isize, (isize, f64, isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn CallSandboxed_isize(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        Self::Call_isize(this, args, args_2, args_3)
    }
}

impl GeneratedCode_isize_isize_a07f {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_1cea9(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_2c832(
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
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_308b9(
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
        Self::internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_2c832(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_c73c {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_ad5ac(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_24528(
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
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_a7dc6(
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
        Self::internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_24528(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_bd22 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_9c53f(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr) }
    }

    #[inline]
    pub unsafe fn internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_54139(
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
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_89544(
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
        Self::internal_Call_isize_isize_isize_isize_isize_isize_isize_isize_54139(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10,
        )
    }
}

impl GeneratedCode_isize_isize_isize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_77274(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_isize_isize_1baed(this: *mut Self, args: isize, args_2: isize) -> isize {
        rt::call_machine_code::<isize, (isize, isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }

    #[inline]
    pub unsafe fn CallSandboxed_isize(this: *mut Self, args: isize, args_2: isize) -> isize {
        Self::internal_Call_isize_isize_1baed(this, args, args_2)
    }
}

impl GeneratedCode_isize_isize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_30115(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_isize_a4625(this: *mut Self, args: isize) -> isize {
        rt::call_machine_code::<isize, (isize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_isize_e11b8(this: *mut Self, args: isize) -> isize {
        Self::internal_Call_isize_a4625(this, args)
    }
}

impl internal_GeneratedCode_f6563<isize, unsafe fn() -> isize> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_5e5fa(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_ddc55(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_6681f(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_5e5fa(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn internal_Call_d48a2(this: *mut Self) -> isize {
        rt::call_machine_code::<isize, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_95d25(this: *mut Self) -> isize { Self::internal_Call_d48a2(this) }
}

impl internal_GeneratedCode_f6563<i16, unsafe fn() -> i16> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_8b2d8(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_91e0c(this: *mut Self) -> i16 {
        rt::call_machine_code::<i16, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_d799b(this: *mut Self) -> i16 { Self::internal_Call_91e0c(this) }
}

impl internal_GeneratedCode_f6563<i8, unsafe fn() -> i8> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_775be(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_fc5b2(this: *mut Self) -> i8 {
        rt::call_machine_code::<i8, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_17daa(this: *mut Self) -> i8 { Self::internal_Call_fc5b2(this) }
}

impl internal_GeneratedCode_f6563<u8, unsafe fn() -> u8> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_f5089(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_c4905(this: *mut Self) -> u8 {
        rt::call_machine_code::<u8, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_77635(this: *mut Self) -> u8 { Self::internal_Call_c4905(this) }
}

impl GeneratedCode_u32_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_76569(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f64(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (f64, f64, f64, f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_f64(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        Self::Call_f64(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_f64 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_3bcd6(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_7aeca(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_3bcd6(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn internal_Call_f64_c68d4(this: *mut Self, args: f64) -> u32 {
        rt::call_machine_code::<u32, (f64,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_u32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_50a9a(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        rt::call_machine_code::<u32, (f32, f32, f32, f32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        Self::Call(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_u32_u32_f32_f64 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_991b1(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u32_u32_f32_f64(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, f32, f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_u32_u32_f32_f64(
        this: *mut Self,
        args: u32,
        args_2: u32,
        args_3: f32,
        args_4: f64,
    ) -> u32 {
        Self::Call_u32_u32_f32_f64(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_67578(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u32_u32_u32_u32(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32, u32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_u32_u32_u32_u32(
        this: *mut Self,
        args: u32,
        args_2: u32,
        args_3: u32,
        args_4: u32,
    ) -> u32 {
        Self::Call_u32_u32_u32_u32(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_36e7a(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_u32_u32_u32_3a162(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_u32_u32_u32_5a8c9(
        this: *mut Self,
        args: u32,
        args_2: u32,
        args_3: u32,
    ) -> u32 {
        Self::internal_Call_u32_u32_u32_3a162(this, args, args_2, args_3)
    }
}

impl GeneratedCode_u32_u32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_17e49(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_u32_6d258(this: *mut Self, args: u32) -> u32 {
        rt::call_machine_code::<u32, (u32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_u32_e5fdd(this: *mut Self, args: u32) -> u32 {
        Self::internal_Call_u32_6d258(this, args)
    }
}

impl GeneratedCode_u32_usize_usize_usize_usize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_57347(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_usize(this: *mut Self, args: usize, args_2: usize, args_3: usize, args_4: usize) -> u32 {
        rt::call_machine_code::<u32, (usize, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn CallSandboxed_usize(
        this: *mut Self,
        args: usize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
    ) -> u32 {
        Self::Call_usize(this, args, args_2, args_3, args_4)
    }
}

impl internal_GeneratedCode_f6563<u32, unsafe fn() -> u32> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_e2862(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_9ed63(this: *mut Self) -> u32 {
        rt::call_machine_code::<u32, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_b6f34(this: *mut Self) -> u32 { Self::internal_Call_9ed63(this) }
}

impl GeneratedCode_usize_i32 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_c5aee(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_i32_ad49f(this: *mut Self, args: i32) -> usize {
        rt::call_machine_code::<usize, (i32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_i32_400d5(this: *mut Self, args: i32) -> usize {
        Self::internal_Call_i32_ad49f(this, args)
    }
}

impl GeneratedCode_usize_usize {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_30eb3(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_1f94f(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_usize_5756e(this: *mut Self, args: usize) -> usize {
        rt::call_machine_code::<usize, (usize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_usize_741c9(this: *mut Self, args: usize) -> usize {
        Self::internal_Call_usize_5756e(this, args)
    }
}

impl internal_GeneratedCode_f6563<usize, unsafe fn() -> usize> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_42632(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromCode_Isolate_ptr_Tagged_Code_f343f(
        isolate: *mut Isolate,
        code: internal_Tagged_c3d49<Code, Tagged_HeapObject>,
    ) -> Self {
        Self::internal_FromAddress_Isolate_ptr_usize_42632(isolate, Code::instruction_start(code.op_arrow()))
    }

    #[inline]
    pub unsafe fn internal_Call_259a8(this: *mut Self) -> usize {
        rt::call_machine_code::<usize, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_27427(this: *mut Self) -> usize { Self::internal_Call_259a8(this) }
}

impl internal_GeneratedCode_f6563<u16, unsafe fn() -> u16> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_cfaf8(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_6fb2d(this: *mut Self) -> u16 {
        rt::call_machine_code::<u16, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_b1177(this: *mut Self) -> u16 { Self::internal_Call_6fb2d(this) }
}

impl internal_GeneratedCode_f6563<*mut rt::c_void, unsafe fn() -> *mut rt::c_void> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_b87d4(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_56253(this: *mut Self) -> *mut rt::c_void {
        rt::call_machine_code::<*mut rt::c_void, ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_60827(this: *mut Self) -> *mut rt::c_void { Self::internal_Call_56253(this) }
}

impl GeneratedCode_void_void_ptr_8696 {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_8cd79(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_void_ptr_void_ptr_void_ptr_72886(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_void_ptr_void_ptr_void_ptr_bad72(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        Self::internal_Call_void_ptr_void_ptr_void_ptr_void_ptr_72886(this, args, args_2, args_3, args_4);
    }
}

impl GeneratedCode_void_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_740e1(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_void_ptr_void_ptr_b2d00(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_void_ptr_void_ptr_2c198(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        Self::internal_Call_void_ptr_void_ptr_void_ptr_b2d00(this, args, args_2, args_3);
    }
}

impl GeneratedCode_void_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_a6a64(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_void_ptr_dff85(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
    ) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_void_ptr_b0ac2(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
    ) {
        Self::internal_Call_void_ptr_void_ptr_dff85(this, args, args_2);
    }
}

impl GeneratedCode_void_void_ptr {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_0e9ad(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_void_ptr_b5cac(this: *mut Self, args: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_void_ptr_cf23d(this: *mut Self, args: *mut rt::c_void) {
        Self::internal_Call_void_ptr_b5cac(this, args);
    }
}

impl internal_GeneratedCode_f6563<(), unsafe fn()> {
    #[inline]
    pub unsafe fn internal_FromAddress_Isolate_ptr_usize_d2185(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(addr), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_e492f(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_b2755(this: *mut Self) {
        rt::call_machine_code::<(), ()>(rt::fn_address((*this).fn_ptr_), ())
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_95b9d(this: *mut Self) { Self::internal_Call_b2755(this); }
}

impl GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_28c6a(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f64_ptr(this: *mut Self, args: *mut f64, args_2: *mut f64, args_3: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64, *mut f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_f64_ptr_f64_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_dcd6b(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f64_ptr_f64_ptr(this: *mut Self, args: *mut f64, args_2: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_f64_ptr_u16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_3d2a1(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f64_ptr_u16_ptr(this: *mut Self, args: *mut f64, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut u16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_fafb3(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f32_ptr(this: *mut Self, args: *mut f32, args_2: *mut f32, args_3: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32, *mut f32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_f32_ptr_f32_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_fa831(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f32_ptr_f32_ptr(this: *mut Self, args: *mut f32, args_2: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_f32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_5949b(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_f32_ptr_i32_ptr(this: *mut Self, args: *mut f32, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_375d1(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i32(this: *mut Self, args: i32, args_2: *mut i32, args_3: *mut i32, args_4: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (i32, *mut i32, *mut i32, *mut i32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_isize_ptr_isize_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_3e054(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_isize_ptr(this: *mut Self, args: *mut isize, args_2: *mut isize) -> i32 {
        rt::call_machine_code::<i32, (*mut isize, *mut isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_isize_4703 {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_a8795(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_isize(
        this: *mut Self,
        args: isize,
        args_2: *mut isize,
        args_3: *mut isize,
        args_4: *mut isize,
    ) -> i32 {
        rt::call_machine_code::<i32, (isize, *mut isize, *mut isize, *mut isize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_isize_isize {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_455fc(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_isize_isize_f4acb(this: *mut Self, args: isize, args_2: isize) -> i32 {
        rt::call_machine_code::<i32, (isize, isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i16_ptr_i32_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_5beac(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i16_ptr(this: *mut Self, args: *mut i16, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut i16, *mut i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_1638a(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i16(this: *mut Self, args: i16, args_2: *mut i16, args_3: *mut i16, args_4: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (i16, *mut i16, *mut i16, *mut i16)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_i8_ptr_i16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_358f6(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i8_ptr_i16_ptr(this: *mut Self, args: *mut i8, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_17a8a(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i8_ptr(this: *mut Self, args: *mut i8, args_2: *mut i8, args_3: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8, *mut i16)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_i8_ptr_i8_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_e91fa(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i8_ptr_i8_ptr(this: *mut Self, args: *mut i8, args_2: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_ecd9d(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_i8(this: *mut Self, args: i8, args_2: *mut i8, args_3: *mut i8, args_4: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (i8, *mut i8, *mut i8, *mut i8)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_u8_ptr_u16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_65940(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u8_ptr(this: *mut Self, args: *mut u8, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u8, *mut u16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_usize_ptr_d7e2 {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_1c80b(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_usize_ptr(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut usize,
        args_3: *mut usize,
        args_4: *mut usize,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut usize, *mut usize, *mut usize, *mut usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_usize_ptr_37c0 {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_6c655(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_usize_ptr(this: *mut Self, args: *mut usize, args_2: *mut usize, args_3: *mut usize) -> i32 {
        rt::call_machine_code::<i32, (*mut usize, *mut usize, *mut usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_u16_ptr_i16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_e7ef3(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u16_ptr_i16_ptr(this: *mut Self, args: *mut u16, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut i16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_u16_ptr_u32_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_e19ab(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u16_ptr_u32_ptr(this: *mut Self, args: *mut u16, args_2: *mut u32) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_u16_ptr_u16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_e09ab(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u16_ptr_u16_ptr(this: *mut Self, args: *mut u16, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl internal_GeneratedCode_f6563<i32, unsafe fn() -> i32> {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_57fbe(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_CallSandboxed_66bc5(this: *mut Self) -> i32 { Self::internal_Call_4eda5(this) }
}

impl GeneratedCode_usize_usize_ptr_usize_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_48740(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_usize_ptr(this: *mut Self, args: *mut usize, args_2: *mut usize) -> usize {
        rt::call_machine_code::<usize, (*mut usize, *mut usize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_u16_u16_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_2f361(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u16_ptr(this: *mut Self, args: *mut u16) -> u16 {
        rt::call_machine_code::<u16, (*mut u16,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_void_const_u32_ptr_u32_ptr {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_0e27c(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn Call_u32_ptr(this: *mut Self, args: *const u32, args_2: *mut u32) {
        rt::call_machine_code::<(), (*const u32, *mut u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_void_i32 {
    #[inline]
    pub unsafe fn internal_FromBuffer_Isolate_ptr_u8_ptr_4453e(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate.into(), fn_ptr_: rt::fn_from_word(buffer as usize), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn internal_Call_i32_fa254(this: *mut Self, args: i32) {
        rt::call_machine_code::<(), (i32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}
