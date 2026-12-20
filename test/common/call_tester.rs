// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/call-tester.h

use crate::src::codegen::signature::MachineSignature;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Code, Handle_InstructionStream};
use crate::src::objects::code::Code;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::common::c_signature::CSignature;
use crate::test_::common::copies::src::execution::simulator::GeneratedCode_i32;
use crate::test_::unittests::compiler::codegen_tester::{
    RawMachineAssemblerTester_Tagged_Object, RawMachineAssemblerTester_bool, RawMachineAssemblerTester_f64,
    RawMachineAssemblerTester_i16, RawMachineAssemblerTester_i32_ptr, RawMachineAssemblerTester_i8,
    RawMachineAssemblerTester_isize, RawMachineAssemblerTester_u16, RawMachineAssemblerTester_u8,
    RawMachineAssemblerTester_usize, RawMachineAssemblerTester_void_ptr,
};
use crate::test_::unittests::copies::src::execution::simulator::{
    GeneratedCode_bool_i32_ptr_i32_ptr, GeneratedCode_f64, GeneratedCode_f64_f64, GeneratedCode_f64_f64_f64,
    GeneratedCode_f64_f64_f64_f64_3298, GeneratedCode_f64_isize_isize_8731, GeneratedCode_i16, GeneratedCode_i32_i32,
    GeneratedCode_i32_i32_i32, GeneratedCode_i32_i32_i32_i32, GeneratedCode_i32_i32_i32_u32,
    GeneratedCode_i32_i32_u32_i32, GeneratedCode_i32_i32_u32_u32, GeneratedCode_i32_isize, GeneratedCode_i32_ptr,
    GeneratedCode_i32_u32, GeneratedCode_i32_u32_i32_u32, GeneratedCode_i32_u32_u32, GeneratedCode_i32_u32_u32_u32,
    GeneratedCode_i32_usize, GeneratedCode_i32_void_ptr, GeneratedCode_i32_void_ptr_3196,
    GeneratedCode_i32_void_ptr_d663, GeneratedCode_i32_void_ptr_void_ptr, GeneratedCode_i32_void_ptr_void_ptr_i32,
    GeneratedCode_i32_void_ptr_void_ptr_void_ptr, GeneratedCode_i8, GeneratedCode_isize,
    GeneratedCode_isize_f64_f64_0eb3, GeneratedCode_isize_f64_f64_83b9, GeneratedCode_isize_f64_f64_eb14,
    GeneratedCode_isize_f64_isize_e13c, GeneratedCode_isize_isize, GeneratedCode_isize_isize_a07f,
    GeneratedCode_isize_isize_bd22, GeneratedCode_isize_isize_c73c, GeneratedCode_isize_isize_f64_a5f0,
    GeneratedCode_isize_isize_f64_c577, GeneratedCode_isize_isize_f64_isize, GeneratedCode_isize_isize_isize,
    GeneratedCode_u16, GeneratedCode_u32, GeneratedCode_u32_f32_f32_f32_f32, GeneratedCode_u32_f64_f64_f64_f64,
    GeneratedCode_u32_u32, GeneratedCode_u32_u32_u32_f32_f64, GeneratedCode_u32_u32_u32_u32,
    GeneratedCode_u32_u32_u32_u32_u32, GeneratedCode_u32_usize_usize_usize_usize, GeneratedCode_u8,
    GeneratedCode_usize, GeneratedCode_usize_i32, GeneratedCode_usize_usize, GeneratedCode_void,
    GeneratedCode_void_ptr, GeneratedCode_void_void_ptr, GeneratedCode_void_void_ptr_8696,
    GeneratedCode_void_void_ptr_void_ptr, GeneratedCode_void_void_ptr_void_ptr_void_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_bool_vtable {
    pub destroy: unsafe fn(*mut CallHelper_bool),
    pub delete: unsafe fn(*mut CallHelper_bool),
    pub Generate: unsafe fn(*mut CallHelper_bool) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_bool {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_bool_VTABLE: rt::Const<(rt::VTable<CallHelper_bool_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_bool_vtable {
        destroy: CallHelper_bool::dtor,
        delete: |p0| unsafe {
            CallHelper_bool::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_f64_vtable {
    pub destroy: unsafe fn(*mut CallHelper_f64),
    pub delete: unsafe fn(*mut CallHelper_f64),
    pub Generate: unsafe fn(*mut CallHelper_f64) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_f64 {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_f64_VTABLE: rt::Const<(rt::VTable<CallHelper_f64_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_f64_vtable {
        destroy: CallHelper_f64::dtor,
        delete: |p0| unsafe {
            CallHelper_f64::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i32_ptr_vtable {
    pub destroy: unsafe fn(*mut CallHelper_i32_ptr),
    pub delete: unsafe fn(*mut CallHelper_i32_ptr),
    pub Generate: unsafe fn(*mut CallHelper_i32_ptr) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i32_ptr {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_i32_ptr_VTABLE: rt::Const<(rt::VTable<CallHelper_i32_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_i32_ptr_vtable {
            destroy: CallHelper_i32_ptr::dtor,
            delete: |p0| unsafe {
                CallHelper_i32_ptr::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Generate: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i32_vtable {
    pub destroy: unsafe fn(*mut CallHelper_i32),
    pub delete: unsafe fn(*mut CallHelper_i32),
    pub Generate: unsafe fn(*mut CallHelper_i32) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i32 {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_i32_VTABLE: rt::Const<(rt::VTable<CallHelper_i32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_i32_vtable {
        destroy: CallHelper_i32::dtor,
        delete: |p0| unsafe {
            CallHelper_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_isize_vtable {
    pub destroy: unsafe fn(*mut CallHelper_isize),
    pub delete: unsafe fn(*mut CallHelper_isize),
    pub Generate: unsafe fn(*mut CallHelper_isize) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_isize {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_isize_VTABLE: rt::Const<(rt::VTable<CallHelper_isize_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_isize_vtable {
        destroy: CallHelper_isize::dtor,
        delete: |p0| unsafe {
            CallHelper_isize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i16_vtable {
    pub destroy: unsafe fn(*mut CallHelper_i16),
    pub delete: unsafe fn(*mut CallHelper_i16),
    pub Generate: unsafe fn(*mut CallHelper_i16) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i16 {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_i16_VTABLE: rt::Const<(rt::VTable<CallHelper_i16_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_i16_vtable {
        destroy: CallHelper_i16::dtor,
        delete: |p0| unsafe {
            CallHelper_i16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i8_vtable {
    pub destroy: unsafe fn(*mut CallHelper_i8),
    pub delete: unsafe fn(*mut CallHelper_i8),
    pub Generate: unsafe fn(*mut CallHelper_i8) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_i8 {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_i8_VTABLE: rt::Const<(rt::VTable<CallHelper_i8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_i8_vtable {
        destroy: CallHelper_i8::dtor,
        delete: |p0| unsafe {
            CallHelper_i8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_u8_vtable {
    pub destroy: unsafe fn(*mut CallHelper_u8),
    pub delete: unsafe fn(*mut CallHelper_u8),
    pub Generate: unsafe fn(*mut CallHelper_u8) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_u8 {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_u8_VTABLE: rt::Const<(rt::VTable<CallHelper_u8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_u8_vtable {
        destroy: CallHelper_u8::dtor,
        delete: |p0| unsafe {
            CallHelper_u8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_u32_vtable {
    pub destroy: unsafe fn(*mut CallHelper_u32),
    pub delete: unsafe fn(*mut CallHelper_u32),
    pub Generate: unsafe fn(*mut CallHelper_u32) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_u32 {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_u32_VTABLE: rt::Const<(rt::VTable<CallHelper_u32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_u32_vtable {
        destroy: CallHelper_u32::dtor,
        delete: |p0| unsafe {
            CallHelper_u32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_usize_vtable {
    pub destroy: unsafe fn(*mut CallHelper_usize),
    pub delete: unsafe fn(*mut CallHelper_usize),
    pub Generate: unsafe fn(*mut CallHelper_usize) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_usize {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_usize_VTABLE: rt::Const<(rt::VTable<CallHelper_usize_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_usize_vtable {
        destroy: CallHelper_usize::dtor,
        delete: |p0| unsafe {
            CallHelper_usize::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_u16_vtable {
    pub destroy: unsafe fn(*mut CallHelper_u16),
    pub delete: unsafe fn(*mut CallHelper_u16),
    pub Generate: unsafe fn(*mut CallHelper_u16) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_u16 {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_u16_VTABLE: rt::Const<(rt::VTable<CallHelper_u16_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_u16_vtable {
        destroy: CallHelper_u16::dtor,
        delete: |p0| unsafe {
            CallHelper_u16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_Tagged_Object_vtable {
    pub destroy: unsafe fn(*mut CallHelper_Tagged_Object),
    pub delete: unsafe fn(*mut CallHelper_Tagged_Object),
    pub Generate: unsafe fn(*mut CallHelper_Tagged_Object) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_Tagged_Object {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_Tagged_Object_VTABLE: rt::Const<(rt::VTable<CallHelper_Tagged_Object_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_Tagged_Object_vtable {
            destroy: CallHelper_Tagged_Object::dtor,
            delete: |p0| unsafe {
                CallHelper_Tagged_Object::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Generate: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_void_ptr_vtable {
    pub destroy: unsafe fn(*mut CallHelper_void_ptr),
    pub delete: unsafe fn(*mut CallHelper_void_ptr),
    pub Generate: unsafe fn(*mut CallHelper_void_ptr) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_void_ptr {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_void_ptr_VTABLE: rt::Const<(rt::VTable<CallHelper_void_ptr_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_void_ptr_vtable {
            destroy: CallHelper_void_ptr::dtor,
            delete: |p0| unsafe {
                CallHelper_void_ptr::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Generate: |p0| rt::pure_virtual(),
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_void_vtable {
    pub destroy: unsafe fn(*mut CallHelper_void),
    pub delete: unsafe fn(*mut CallHelper_void),
    pub Generate: unsafe fn(*mut CallHelper_void) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_void {
    pub vptr: *const rt::Table,
    pub csig_: *mut MachineSignature,
    pub isolate_: *mut Isolate,
}

pub static CallHelper_void_VTABLE: rt::Const<(rt::VTable<CallHelper_void_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_void_vtable {
        destroy: CallHelper_void::dtor,
        delete: |p0| unsafe {
            CallHelper_void::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
    },
},));

impl CallHelper_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_f64 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_i32_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_i32_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_isize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_i16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_i16_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_i8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_i8_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_u8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_u8_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_u32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_usize {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_u16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_u16_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_Tagged_Object {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_Tagged_Object_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_void_ptr {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_void {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = &raw const CallHelper_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }
}

impl CallHelper_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_i32_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_i16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_i8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_u8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_u32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_u16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_Tagged_Object {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_void_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_void {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl CallHelper_bool {
    #[inline]
    pub unsafe fn Call_i32_ptr_i32_ptr(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        CSignature::VerifyParams_i32_ptr_i32_ptr((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_bool::Generate(this as *mut RawMachineAssemblerTester_bool);
        let mut fn_ = GeneratedCode_bool_i32_ptr_i32_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_bool_i32_ptr_i32_ptr::CallSandboxed(&raw mut fn_, args, args_2)
    }
}

impl CallHelper_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> f64 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_f64::Generate(this as *mut RawMachineAssemblerTester_f64);
        let mut fn_ = GeneratedCode_f64::FromAddress((*this).isolate_, entry);
        GeneratedCode_f64::CallSandboxed(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64_b5bd(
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
        CSignature::VerifyParams_f64_f64_f64_f64_ec06((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_f64::Generate(this as *mut RawMachineAssemblerTester_f64);
        let mut fn_ = GeneratedCode_f64_f64_f64_f64_3298::FromAddress((*this).isolate_, entry);
        GeneratedCode_f64_f64_f64_f64_3298::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_f64_f64(this: *mut Self, args: f64, args_2: f64) -> f64 {
        CSignature::VerifyParams_f64_f64((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_f64::Generate(this as *mut RawMachineAssemblerTester_f64);
        let mut fn_ = GeneratedCode_f64_f64_f64::FromAddress((*this).isolate_, entry);
        GeneratedCode_f64_f64_f64::CallSandboxed(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn Call_f64(this: *mut Self, args: f64) -> f64 {
        CSignature::VerifyParams_f64((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_f64::Generate(this as *mut RawMachineAssemblerTester_f64);
        let mut fn_ = GeneratedCode_f64_f64::FromAddress((*this).isolate_, entry);
        GeneratedCode_f64_f64::CallSandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_isize_isize_1f55(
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
        CSignature::VerifyParams_isize_isize_2e8d((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_f64::Generate(this as *mut RawMachineAssemblerTester_f64);
        let mut fn_ = GeneratedCode_f64_isize_isize_8731::FromAddress((*this).isolate_, entry);
        GeneratedCode_f64_isize_isize_8731::CallSandboxed(
            &raw mut fn_,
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

impl CallHelper_i32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> *mut i32 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_i32_ptr::Generate(this as *mut RawMachineAssemblerTester_i32_ptr);
        let mut fn_ = GeneratedCode_i32_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_ptr::CallSandboxed(&raw mut fn_)
    }
}

impl CallHelper_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i32 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32::CallSandboxed(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn Call_i32_i32_i32(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        CSignature::VerifyParams_i32_i32_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32_i32_i32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_i32_i32_i32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32_i32_u32(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        CSignature::VerifyParams_i32_i32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32_i32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_i32_i32_u32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32_i32(this: *mut Self, args: i32, args_2: i32) -> i32 {
        CSignature::VerifyParams_i32_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32_i32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_i32_i32::CallSandboxed(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn Call_i32_u32_i32(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        CSignature::VerifyParams_i32_u32_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32_u32_i32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_i32_u32_i32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32_u32_u32(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        CSignature::VerifyParams_i32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32_u32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_i32_u32_u32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32(this: *mut Self, args: i32) -> i32 {
        CSignature::VerifyParams_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_i32::CallSandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_isize(this: *mut Self, args: isize) -> i32 {
        CSignature::VerifyParams_isize((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_isize::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_isize::CallSandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_u32_i32_u32(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        CSignature::VerifyParams_u32_i32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_u32_i32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_u32_i32_u32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_u32_u32_u32(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 {
        CSignature::VerifyParams_u32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_u32_u32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_u32_u32_u32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_u32_u32(this: *mut Self, args: u32, args_2: u32) -> i32 {
        CSignature::VerifyParams_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_u32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_u32_u32::CallSandboxed(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn Call_u32(this: *mut Self, args: u32) -> i32 {
        CSignature::VerifyParams_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_u32::CallSandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_usize(this: *mut Self, args: usize) -> i32 {
        CSignature::VerifyParams_usize((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_usize::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_usize::CallSandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_void_ptr_void_ptr_i32(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: i32,
    ) -> i32 {
        CSignature::VerifyParams_void_ptr_void_ptr_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr_void_ptr_i32::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr_void_ptr_i32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_void_ptr_200d(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        CSignature::VerifyParams_void_ptr_6116((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr_d663::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr_d663::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn Call_void_ptr_903b(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) -> i32 {
        CSignature::VerifyParams_void_ptr_abbe((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr_3196::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr_3196::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_void_ptr_void_ptr_void_ptr(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) -> i32 {
        CSignature::VerifyParams_void_ptr_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr_void_ptr_void_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr_void_ptr_void_ptr::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_void_ptr_void_ptr(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) -> i32 {
        CSignature::VerifyParams_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr_void_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr_void_ptr::CallSandboxed(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn Call_void_ptr(this: *mut Self, args: *mut rt::c_void) -> i32 {
        CSignature::VerifyParams_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_i32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr::CallSandboxed(&raw mut fn_, args)
    }
}

impl CallHelper_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> isize {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize::CallSandboxed(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64_7f9d(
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
        CSignature::VerifyParams_f64_f64_f64_f64_bc47((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_f64_f64_83b9::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_f64_f64_83b9::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64_d162(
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
        CSignature::VerifyParams_f64_f64_f64_f64_c49b((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_f64_f64_eb14::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_f64_f64_eb14::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64_94af(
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
        CSignature::VerifyParams_f64_f64_f64_f64_cdd2((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_f64_f64_0eb3::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_f64_f64_0eb3::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_f64_isize_f64_42bd(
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
        CSignature::VerifyParams_f64_isize_f64_260a((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_f64_isize_e13c::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_f64_isize_e13c::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_isize_f64_isize_32b8(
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
        CSignature::VerifyParams_isize_f64_isize_4931((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize_f64_a5f0::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize_f64_a5f0::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_isize_f64_isize_b2d5(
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
        CSignature::VerifyParams_isize_f64_isize_d4f4((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize_f64_c577::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize_f64_c577::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_isize_f64_isize(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        CSignature::VerifyParams_isize_f64_isize((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize_f64_isize::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize_f64_isize::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_isize_isize_4c6a(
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
        CSignature::VerifyParams_isize_isize_715b((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize_a07f::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize_a07f::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_isize_isize_be89(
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
        CSignature::VerifyParams_isize_isize_d8f3((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize_c73c::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize_c73c::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_isize_isize_8c29(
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
        CSignature::VerifyParams_isize_isize_516c((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize_bd22::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize_bd22::CallSandboxed(
            &raw mut fn_,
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

    #[inline]
    pub unsafe fn Call_isize_isize(this: *mut Self, args: isize, args_2: isize) -> isize {
        CSignature::VerifyParams_isize_isize((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize_isize::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize_isize::CallSandboxed(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn Call_isize(this: *mut Self, args: isize) -> isize {
        CSignature::VerifyParams_isize((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize::FromAddress((*this).isolate_, entry);
        GeneratedCode_isize_isize::CallSandboxed(&raw mut fn_, args)
    }
}

impl CallHelper_i16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i16 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_i16::Generate(this as *mut RawMachineAssemblerTester_i16);
        let mut fn_ = GeneratedCode_i16::FromAddress((*this).isolate_, entry);
        GeneratedCode_i16::CallSandboxed(&raw mut fn_)
    }
}

impl CallHelper_i8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i8 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_i8::Generate(this as *mut RawMachineAssemblerTester_i8);
        let mut fn_ = GeneratedCode_i8::FromAddress((*this).isolate_, entry);
        GeneratedCode_i8::CallSandboxed(&raw mut fn_)
    }
}

impl CallHelper_u8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> u8 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_u8::Generate(this as *mut RawMachineAssemblerTester_u8);
        let mut fn_ = GeneratedCode_u8::FromAddress((*this).isolate_, entry);
        GeneratedCode_u8::CallSandboxed(&raw mut fn_)
    }
}

impl CallHelper_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> u32 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32::CallSandboxed(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        CSignature::VerifyParams_f64_f64_f64_f64((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_f64_f64_f64_f64::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32_f64_f64_f64_f64::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_f32_f32_f32_f32(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        CSignature::VerifyParams_f32_f32_f32_f32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_f32_f32_f32_f32::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32_f32_f32_f32_f32::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_u32_u32_f32_f64(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        CSignature::VerifyParams_u32_u32_f32_f64((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_u32_u32_f32_f64::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32_u32_u32_f32_f64::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_u32_u32_u32_u32(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        CSignature::VerifyParams_u32_u32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_u32_u32_u32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32_u32_u32_u32_u32::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_u32_u32_u32(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 {
        CSignature::VerifyParams_u32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_u32_u32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32_u32_u32_u32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_u32(this: *mut Self, args: u32) -> u32 {
        CSignature::VerifyParams_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_u32::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32_u32::CallSandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_usize_usize_usize_usize(
        this: *mut Self,
        args: usize,
        args_2: usize,
        args_3: usize,
        args_4: usize,
    ) -> u32 {
        CSignature::VerifyParams_usize_usize_usize_usize((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_u32_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_usize_usize_usize_usize::FromAddress((*this).isolate_, entry);
        GeneratedCode_u32_usize_usize_usize_usize::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }
}

impl CallHelper_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> usize {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_usize::Generate(this as *mut RawMachineAssemblerTester_usize);
        let mut fn_ = GeneratedCode_usize::FromAddress((*this).isolate_, entry);
        GeneratedCode_usize::CallSandboxed(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn Call_usize(this: *mut Self, args: usize) -> usize {
        CSignature::VerifyParams_usize((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_usize::Generate(this as *mut RawMachineAssemblerTester_usize);
        let mut fn_ = GeneratedCode_usize_usize::FromAddress((*this).isolate_, entry);
        GeneratedCode_usize_usize::CallSandboxed(&raw mut fn_, args)
    }
}

impl CallHelper_u16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> u16 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_u16::Generate(this as *mut RawMachineAssemblerTester_u16);
        let mut fn_ = GeneratedCode_u16::FromAddress((*this).isolate_, entry);
        GeneratedCode_u16::CallSandboxed(&raw mut fn_)
    }
}

impl CallHelper_void_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> *mut rt::c_void {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize =
            RawMachineAssemblerTester_void_ptr::Generate(this as *mut RawMachineAssemblerTester_void_ptr);
        let mut fn_ = GeneratedCode_void_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_void_ptr::CallSandboxed(&raw mut fn_)
    }
}

impl CallHelper_void {
    #[inline]
    pub unsafe fn Call(this: *mut Self) {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_void_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_void::FromAddress((*this).isolate_, entry);
        GeneratedCode_void::CallSandboxed(&raw mut fn_);
    }

    #[inline]
    pub unsafe fn Call_void_ptr_3bde(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        CSignature::VerifyParams_void_ptr_abbe((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_void_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_void_void_ptr_8696::FromAddress((*this).isolate_, entry);
        GeneratedCode_void_void_ptr_8696::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn Call_void_ptr_void_ptr_void_ptr(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        CSignature::VerifyParams_void_ptr_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_void_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_void_void_ptr_void_ptr_void_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_void_void_ptr_void_ptr_void_ptr::CallSandboxed(&raw mut fn_, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn Call_void_ptr_void_ptr(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        CSignature::VerifyParams_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_void_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_void_void_ptr_void_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_void_void_ptr_void_ptr::CallSandboxed(&raw mut fn_, args, args_2);
    }

    #[inline]
    pub unsafe fn Call_void_ptr(this: *mut Self, args: *mut rt::c_void) {
        CSignature::VerifyParams_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_void_vtable)).Generate)(this);
        let mut fn_ = GeneratedCode_void_void_ptr::FromAddress((*this).isolate_, entry);
        GeneratedCode_void_void_ptr::CallSandboxed(&raw mut fn_, args);
    }
}

impl CallHelper_Tagged_Object {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> Tagged_Object {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize =
            RawMachineAssemblerTester_Tagged_Object::Generate(this as *mut RawMachineAssemblerTester_Tagged_Object);
        let mut fn_ = GeneratedCode_usize::FromAddress((*this).isolate_, entry);
        Tagged_Object::new_usize(GeneratedCode_usize::CallSandboxed(&raw mut fn_))
    }

    #[inline]
    pub unsafe fn Call_i32(this: *mut Self, args: i32) -> Tagged_Object {
        CSignature::VerifyParams_i32((*this).csig_);
        let entry: usize =
            RawMachineAssemblerTester_Tagged_Object::Generate(this as *mut RawMachineAssemblerTester_Tagged_Object);
        let mut fn_ = GeneratedCode_usize_i32::FromAddress((*this).isolate_, entry);
        Tagged_Object::new_usize(GeneratedCode_usize_i32::CallSandboxed(&raw mut fn_, args))
    }
}

// A call helper that calls the given code object assuming C calling convention.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRunner_i32 {
    pub base: CallHelper_i32,
    pub istream_: Handle_InstructionStream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRunner_i32_vtable {
    pub destroy: unsafe fn(*mut CodeRunner_i32),
    pub delete: unsafe fn(*mut CodeRunner_i32),
    pub Generate: unsafe fn(*mut CodeRunner_i32) -> usize,
}

pub static CodeRunner_i32_VTABLE: rt::Const<(rt::VTable<CodeRunner_i32_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeRunner_i32_vtable {
        destroy: CodeRunner_i32::dtor,
        delete: |p0| unsafe {
            CodeRunner_i32::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: CodeRunner_i32::Generate,
    },
},));

impl CodeRunner_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, code: DirectHandle_Code, csig: *mut MachineSignature) {
        CallHelper_i32::ctor(this as *mut CallHelper_i32, isolate, csig);
        (*this).base.vptr = &raw const CodeRunner_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).istream_ = Handle_InstructionStream::new_Tagged_InstructionStream_Isolate_ptr(
            Code::instruction_stream(code.op_arrow().op_arrow().op_arrow()),
            isolate,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper_i32::dtor(this as *mut CallHelper_i32); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        InstructionStream::instruction_start((*this).istream_.op_arrow().op_arrow())
    }
}
