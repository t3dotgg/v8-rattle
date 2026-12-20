// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/call-tester.h

use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    GeneratedCode_bool_i32_ptr_i32_ptr, GeneratedCode_f64_f64, GeneratedCode_f64_f64_f64,
    GeneratedCode_f64_f64_f64_f64_3298, GeneratedCode_f64_isize_isize_8731, GeneratedCode_i32_i32,
    GeneratedCode_i32_i32_i32, GeneratedCode_i32_i32_i32_i32, GeneratedCode_i32_i32_i32_u32,
    GeneratedCode_i32_i32_u32_i32, GeneratedCode_i32_i32_u32_u32, GeneratedCode_i32_isize, GeneratedCode_i32_u32,
    GeneratedCode_i32_u32_i32_u32, GeneratedCode_i32_u32_u32, GeneratedCode_i32_u32_u32_u32, GeneratedCode_i32_usize,
    GeneratedCode_i32_void_ptr, GeneratedCode_i32_void_ptr_3196, GeneratedCode_i32_void_ptr_void_ptr,
    GeneratedCode_i32_void_ptr_void_ptr_i32, GeneratedCode_i32_void_ptr_void_ptr_void_ptr,
    GeneratedCode_isize_f64_f64_0eb3, GeneratedCode_isize_f64_f64_83b9, GeneratedCode_isize_f64_f64_eb14,
    GeneratedCode_isize_f64_isize_e13c, GeneratedCode_isize_isize, GeneratedCode_isize_isize_a07f,
    GeneratedCode_isize_isize_bd22, GeneratedCode_isize_isize_c73c, GeneratedCode_isize_isize_f64_a5f0,
    GeneratedCode_isize_isize_f64_isize, GeneratedCode_isize_isize_isize, GeneratedCode_u32_f32_f32_f32_f32,
    GeneratedCode_u32_f64_f64_f64_f64, GeneratedCode_u32_u32, GeneratedCode_u32_u32_u32_f32_f64,
    GeneratedCode_u32_u32_u32_u32, GeneratedCode_u32_u32_u32_u32_u32, GeneratedCode_u32_usize_usize_usize_usize,
    GeneratedCode_usize_i32, GeneratedCode_usize_usize, GeneratedCode_void_void_ptr, GeneratedCode_void_void_ptr_8696,
    GeneratedCode_void_void_ptr_void_ptr, GeneratedCode_void_void_ptr_void_ptr_void_ptr, internal_GeneratedCode_f6563,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::code::Code;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::common::c_signature::CSignature;
use crate::test_::unittests::compiler::codegen_tester::{
    RawMachineAssemblerTester_Tagged_Object, RawMachineAssemblerTester_bool, RawMachineAssemblerTester_f64,
    RawMachineAssemblerTester_i16, RawMachineAssemblerTester_i32_ptr, RawMachineAssemblerTester_i8,
    RawMachineAssemblerTester_isize, RawMachineAssemblerTester_u16, RawMachineAssemblerTester_u8,
    RawMachineAssemblerTester_usize, RawMachineAssemblerTester_void_ptr,
};
use crate::test_::unittests::copies::src::execution::simulator::{
    GeneratedCode_i32_void_ptr_d663, GeneratedCode_isize_isize_f64_c577,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_vtable<R> {
    pub destroy: unsafe fn(*mut CallHelper<R>),
    pub delete: unsafe fn(*mut CallHelper<R>),
    pub Generate: unsafe fn(*mut CallHelper<R>) -> usize,
    pub _of: std::marker::PhantomData<R>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper<R> {
    pub vptr: *const rt::Table,
    pub csig_: *mut Signature<MachineType>,
    pub isolate_: *mut Isolate,
    pub _of: std::marker::PhantomData<R>,
}

pub static CallHelper_bool_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<bool> {
        destroy: CallHelper::<bool>::compiler_dtor_2eb12,
        delete: |p0| unsafe {
            CallHelper::<bool>::compiler_dtor_2eb12(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_f64_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<f64> {
        destroy: CallHelper::<f64>::compiler_dtor_f9afd,
        delete: |p0| unsafe {
            CallHelper::<f64>::compiler_dtor_f9afd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_i32_ptr_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<*mut i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_vtable::<*mut i32> {
            destroy: CallHelper::<*mut i32>::compiler_dtor_eda1f,
            delete: |p0| unsafe {
                CallHelper::<*mut i32>::compiler_dtor_eda1f(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CallHelper_i32_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<i32> {
        destroy: CallHelper::<i32>::compiler_dtor_3c644,
        delete: |p0| unsafe {
            CallHelper::<i32>::compiler_dtor_3c644(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_isize_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<isize> {
        destroy: CallHelper::<isize>::compiler_dtor_a7008,
        delete: |p0| unsafe {
            CallHelper::<isize>::compiler_dtor_a7008(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_i16_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<i16> {
        destroy: CallHelper::<i16>::compiler_dtor_9a3cd,
        delete: |p0| unsafe {
            CallHelper::<i16>::compiler_dtor_9a3cd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_i8_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<i8> {
        destroy: CallHelper::<i8>::compiler_dtor_b2c76,
        delete: |p0| unsafe {
            CallHelper::<i8>::compiler_dtor_b2c76(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_u8_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<u8> {
        destroy: CallHelper::<u8>::compiler_dtor_cd7cd,
        delete: |p0| unsafe {
            CallHelper::<u8>::compiler_dtor_cd7cd(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_u32_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<u32> {
        destroy: CallHelper::<u32>::compiler_dtor_2f990,
        delete: |p0| unsafe {
            CallHelper::<u32>::compiler_dtor_2f990(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_usize_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<usize> {
        destroy: CallHelper::<usize>::compiler_dtor_35814,
        delete: |p0| unsafe {
            CallHelper::<usize>::compiler_dtor_35814(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_u16_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<u16> {
        destroy: CallHelper::<u16>::compiler_dtor_66864,
        delete: |p0| unsafe {
            CallHelper::<u16>::compiler_dtor_66864(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CallHelper_Tagged_Object_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<Tagged_Object>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_vtable::<Tagged_Object> {
            destroy: CallHelper::<Tagged_Object>::compiler_dtor_2b1e6,
            delete: |p0| unsafe {
                CallHelper::<Tagged_Object>::compiler_dtor_2b1e6(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CallHelper_void_ptr_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<*mut rt::c_void>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_vtable::<*mut rt::c_void> {
            destroy: CallHelper::<*mut rt::c_void>::compiler_dtor_bd6f3,
            delete: |p0| unsafe {
                CallHelper::<*mut rt::c_void>::compiler_dtor_bd6f3(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CallHelper_void_VTABLE: rt::Const<(rt::VTable<CallHelper_vtable<()>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_vtable::<()> {
        destroy: CallHelper::<()>::compiler_dtor_86550,
        delete: |p0| unsafe {
            CallHelper::<()>::compiler_dtor_86550(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

impl CallHelper<bool> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_45948(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_bool_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_2eb12(this: *mut Self) {}

    #[inline]
    pub unsafe fn Call_i32_ptr_i32_ptr(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        CSignature::VerifyParams_i32_ptr_i32_ptr((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_bool::Generate(this as *mut RawMachineAssemblerTester_bool);
        let mut fn_ =
            GeneratedCode_bool_i32_ptr_i32_ptr::internal_FromAddress_Isolate_ptr_usize_14695((*this).isolate_, entry);
        GeneratedCode_bool_i32_ptr_i32_ptr::CallSandboxed_i32_ptr(&raw mut fn_, args, args_2)
    }
}

impl CallHelper<f64> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_6cee6(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_f64_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_f9afd(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_7930d(this: *mut Self) -> f64 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_f64::Generate(this as *mut RawMachineAssemblerTester_f64);
        let mut fn_ =
            internal_GeneratedCode_f6563::<f64, unsafe fn() -> f64>::internal_FromAddress_Isolate_ptr_usize_50195(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<f64, unsafe fn() -> f64>::internal_CallSandboxed_98d59(&raw mut fn_)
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
        let mut fn_ =
            GeneratedCode_f64_f64_f64_f64_3298::internal_FromAddress_Isolate_ptr_usize_cf018((*this).isolate_, entry);
        GeneratedCode_f64_f64_f64_f64_3298::CallSandboxed_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize(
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
        let mut fn_ = GeneratedCode_f64_f64_f64::internal_FromAddress_Isolate_ptr_usize_0f9d9((*this).isolate_, entry);
        GeneratedCode_f64_f64_f64::CallSandboxed(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn Call_f64(this: *mut Self, args: f64) -> f64 {
        CSignature::VerifyParams_f64((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_f64::Generate(this as *mut RawMachineAssemblerTester_f64);
        let mut fn_ = GeneratedCode_f64_f64::internal_FromAddress_Isolate_ptr_usize_638ac((*this).isolate_, entry);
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
        let mut fn_ =
            GeneratedCode_f64_isize_isize_8731::internal_FromAddress_Isolate_ptr_usize_e2ae3((*this).isolate_, entry);
        GeneratedCode_f64_isize_isize_8731::internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_f7e1b(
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

impl CallHelper<*mut i32> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_383ca(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_i32_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_eda1f(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_98cdd(this: *mut Self) -> *mut i32 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_i32_ptr::Generate(this as *mut RawMachineAssemblerTester_i32_ptr);
        let mut fn_ = internal_GeneratedCode_f6563::<*mut i32, unsafe fn() -> *mut i32>::internal_FromAddress_Isolate_ptr_usize_48f43((*this).isolate_, entry);
        internal_GeneratedCode_f6563::<*mut i32, unsafe fn() -> *mut i32>::internal_CallSandboxed_57d3f(&raw mut fn_)
    }
}

impl CallHelper<i32> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_3c644(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_e7059(this: *mut Self) -> i32 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_FromAddress_Isolate_ptr_usize_095f4(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<i32, unsafe fn() -> i32>::internal_CallSandboxed_66bc5(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn Call_i32_i32_i32(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        CSignature::VerifyParams_i32_i32_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_i32_i32_i32::internal_FromAddress_Isolate_ptr_usize_4e0e6((*this).isolate_, entry);
        GeneratedCode_i32_i32_i32_i32::CallSandboxed(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32_i32_u32(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        CSignature::VerifyParams_i32_i32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_i32_i32_u32::internal_FromAddress_Isolate_ptr_usize_36a21((*this).isolate_, entry);
        GeneratedCode_i32_i32_i32_u32::CallSandboxed_i32_i32_u32(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32_i32(this: *mut Self, args: i32, args_2: i32) -> i32 {
        CSignature::VerifyParams_i32_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32_i32::internal_FromAddress_Isolate_ptr_usize_c7ba3((*this).isolate_, entry);
        GeneratedCode_i32_i32_i32::CallSandboxed_i32(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn Call_i32_u32_i32(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        CSignature::VerifyParams_i32_u32_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_i32_u32_i32::internal_FromAddress_Isolate_ptr_usize_72454((*this).isolate_, entry);
        GeneratedCode_i32_i32_u32_i32::CallSandboxed_i32_u32_i32(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32_u32_u32(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        CSignature::VerifyParams_i32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_i32_u32_u32::internal_FromAddress_Isolate_ptr_usize_79c5c((*this).isolate_, entry);
        GeneratedCode_i32_i32_u32_u32::CallSandboxed_i32_u32_u32(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_i32(this: *mut Self, args: i32) -> i32 {
        CSignature::VerifyParams_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_i32::internal_FromAddress_Isolate_ptr_usize_fca20((*this).isolate_, entry);
        GeneratedCode_i32_i32::internal_CallSandboxed_i32_ba9f0(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn compiler_Call_isize_isize_27_85d77(this: *mut Self, args: isize) -> i32 {
        CSignature::VerifyParams_isize((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_isize::internal_FromAddress_Isolate_ptr_usize_7c671((*this).isolate_, entry);
        GeneratedCode_i32_isize::internal_CallSandboxed_isize_9da92(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_u32_i32_u32(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        CSignature::VerifyParams_u32_i32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_u32_i32_u32::internal_FromAddress_Isolate_ptr_usize_7dcc8((*this).isolate_, entry);
        GeneratedCode_i32_u32_i32_u32::CallSandboxed_u32_i32_u32(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_u32_u32_u32_u32_27_4e030(
        this: *mut Self,
        args: u32,
        args_2: u32,
        args_3: u32,
    ) -> i32 {
        CSignature::VerifyParams_u32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_u32_u32_u32::internal_FromAddress_Isolate_ptr_usize_716e3((*this).isolate_, entry);
        GeneratedCode_i32_u32_u32_u32::internal_CallSandboxed_u32_u32_u32_d57d0(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn Call_u32_u32(this: *mut Self, args: u32, args_2: u32) -> i32 {
        CSignature::VerifyParams_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_u32_u32::internal_FromAddress_Isolate_ptr_usize_b364f((*this).isolate_, entry);
        GeneratedCode_i32_u32_u32::CallSandboxed_u32(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_27_8ccd1(this: *mut Self, args: u32) -> i32 {
        CSignature::VerifyParams_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_u32::internal_FromAddress_Isolate_ptr_usize_51c9b((*this).isolate_, entry);
        GeneratedCode_i32_u32::internal_CallSandboxed_u32_04d97(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn compiler_Call_usize_usize_27_cc277(this: *mut Self, args: usize) -> i32 {
        CSignature::VerifyParams_usize((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_usize::internal_FromAddress_Isolate_ptr_usize_14be6((*this).isolate_, entry);
        GeneratedCode_i32_usize::internal_CallSandboxed_usize_45cc7(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn Call_void_ptr_void_ptr_i32(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: i32,
    ) -> i32 {
        CSignature::VerifyParams_void_ptr_void_ptr_i32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr_void_ptr_i32::internal_FromAddress_Isolate_ptr_usize_8ce90(
            (*this).isolate_,
            entry,
        );
        GeneratedCode_i32_void_ptr_void_ptr_i32::CallSandboxed_void_ptr_void_ptr_i32(&raw mut fn_, args, args_2, args_3)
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
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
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
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_void_ptr_3196::internal_FromAddress_Isolate_ptr_usize_57dd1((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr_3196::internal_CallSandboxed_void_ptr_void_ptr_void_ptr_void_ptr_85725(
            &raw mut fn_,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline]
    pub unsafe fn compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_baacb(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) -> i32 {
        CSignature::VerifyParams_void_ptr_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr_void_ptr_void_ptr::internal_FromAddress_Isolate_ptr_usize_2c92c(
            (*this).isolate_,
            entry,
        );
        GeneratedCode_i32_void_ptr_void_ptr_void_ptr::internal_CallSandboxed_void_ptr_void_ptr_void_ptr_e059c(
            &raw mut fn_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_ed015(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
    ) -> i32 {
        CSignature::VerifyParams_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_i32_void_ptr_void_ptr::internal_FromAddress_Isolate_ptr_usize_1c85c((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr_void_ptr::internal_CallSandboxed_void_ptr_void_ptr_f99fd(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn compiler_Call_void_ptr_void_ptr_27_b67b6(this: *mut Self, args: *mut rt::c_void) -> i32 {
        CSignature::VerifyParams_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<i32>)).Generate)(this);
        let mut fn_ = GeneratedCode_i32_void_ptr::internal_FromAddress_Isolate_ptr_usize_502c9((*this).isolate_, entry);
        GeneratedCode_i32_void_ptr::internal_CallSandboxed_void_ptr_b0dd7(&raw mut fn_, args)
    }
}

impl CallHelper<isize> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_0cb56(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_isize_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_a7008(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_c4de9(this: *mut Self) -> isize {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ =
            internal_GeneratedCode_f6563::<isize, unsafe fn() -> isize>::internal_FromAddress_Isolate_ptr_usize_5e5fa(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<isize, unsafe fn() -> isize>::internal_CallSandboxed_95d25(&raw mut fn_)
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
        let mut fn_ =
            GeneratedCode_isize_f64_f64_83b9::internal_FromAddress_Isolate_ptr_usize_3c08d((*this).isolate_, entry);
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
        let mut fn_ =
            GeneratedCode_isize_f64_f64_eb14::internal_FromAddress_Isolate_ptr_usize_fec3c((*this).isolate_, entry);
        GeneratedCode_isize_f64_f64_eb14::CallSandboxed_f64_f64_f64_f64_f64_f64_f64_f64_f64_f64_isize_i(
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
        let mut fn_ =
            GeneratedCode_isize_f64_f64_0eb3::internal_FromAddress_Isolate_ptr_usize_f44bb((*this).isolate_, entry);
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
        let mut fn_ =
            GeneratedCode_isize_f64_isize_e13c::internal_FromAddress_Isolate_ptr_usize_8343e((*this).isolate_, entry);
        GeneratedCode_isize_f64_isize_e13c::CallSandboxed_f64_isize_f64_isize_f64_isize_f64_isize_f64_isi(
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
        let mut fn_ =
            GeneratedCode_isize_isize_f64_a5f0::internal_FromAddress_Isolate_ptr_usize_b4e0f((*this).isolate_, entry);
        GeneratedCode_isize_isize_f64_a5f0::CallSandboxed_isize_f64_isize_f64_isize_f64_isize_f64_isize_f(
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
        let mut fn_ =
            GeneratedCode_isize_isize_f64_isize::internal_FromAddress_Isolate_ptr_usize_afcd6((*this).isolate_, entry);
        GeneratedCode_isize_isize_f64_isize::CallSandboxed_isize(&raw mut fn_, args, args_2, args_3)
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
        let mut fn_ =
            GeneratedCode_isize_isize_a07f::internal_FromAddress_Isolate_ptr_usize_1cea9((*this).isolate_, entry);
        GeneratedCode_isize_isize_a07f::internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_308b9(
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
        let mut fn_ =
            GeneratedCode_isize_isize_c73c::internal_FromAddress_Isolate_ptr_usize_ad5ac((*this).isolate_, entry);
        GeneratedCode_isize_isize_c73c::internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_a7dc6(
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
        let mut fn_ =
            GeneratedCode_isize_isize_bd22::internal_FromAddress_Isolate_ptr_usize_9c53f((*this).isolate_, entry);
        GeneratedCode_isize_isize_bd22::internal_CallSandboxed_isize_isize_isize_isize_isize_isize_isize_isize_89544(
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
        let mut fn_ =
            GeneratedCode_isize_isize_isize::internal_FromAddress_Isolate_ptr_usize_77274((*this).isolate_, entry);
        GeneratedCode_isize_isize_isize::CallSandboxed_isize(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn compiler_Call_isize_isize_27_fa505(this: *mut Self, args: isize) -> isize {
        CSignature::VerifyParams_isize((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_isize::Generate(this as *mut RawMachineAssemblerTester_isize);
        let mut fn_ = GeneratedCode_isize_isize::internal_FromAddress_Isolate_ptr_usize_30115((*this).isolate_, entry);
        GeneratedCode_isize_isize::internal_CallSandboxed_isize_e11b8(&raw mut fn_, args)
    }
}

impl CallHelper<i16> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_6bf40(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_i16_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_9a3cd(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_cae2e(this: *mut Self) -> i16 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_i16::Generate(this as *mut RawMachineAssemblerTester_i16);
        let mut fn_ =
            internal_GeneratedCode_f6563::<i16, unsafe fn() -> i16>::internal_FromAddress_Isolate_ptr_usize_8b2d8(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<i16, unsafe fn() -> i16>::internal_CallSandboxed_d799b(&raw mut fn_)
    }
}

impl CallHelper<i8> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_030d8(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_i8_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_b2c76(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_e8a55(this: *mut Self) -> i8 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_i8::Generate(this as *mut RawMachineAssemblerTester_i8);
        let mut fn_ =
            internal_GeneratedCode_f6563::<i8, unsafe fn() -> i8>::internal_FromAddress_Isolate_ptr_usize_775be(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<i8, unsafe fn() -> i8>::internal_CallSandboxed_17daa(&raw mut fn_)
    }
}

impl CallHelper<u8> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_fff0a(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_u8_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_cd7cd(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_962df(this: *mut Self) -> u8 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_u8::Generate(this as *mut RawMachineAssemblerTester_u8);
        let mut fn_ =
            internal_GeneratedCode_f6563::<u8, unsafe fn() -> u8>::internal_FromAddress_Isolate_ptr_usize_f5089(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<u8, unsafe fn() -> u8>::internal_CallSandboxed_77635(&raw mut fn_)
    }
}

impl CallHelper<u32> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_237af(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_u32_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_2f990(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_f2620(this: *mut Self) -> u32 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ =
            internal_GeneratedCode_f6563::<u32, unsafe fn() -> u32>::internal_FromAddress_Isolate_ptr_usize_e2862(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<u32, unsafe fn() -> u32>::internal_CallSandboxed_b6f34(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64_f64(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        CSignature::VerifyParams_f64_f64_f64_f64((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_u32_f64_f64_f64_f64::internal_FromAddress_Isolate_ptr_usize_76569((*this).isolate_, entry);
        GeneratedCode_u32_f64_f64_f64_f64::CallSandboxed_f64(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_f32_f32_f32_f32(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        CSignature::VerifyParams_f32_f32_f32_f32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_u32_f32_f32_f32_f32::internal_FromAddress_Isolate_ptr_usize_50a9a((*this).isolate_, entry);
        GeneratedCode_u32_f32_f32_f32_f32::CallSandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_u32_u32_f32_f64(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        CSignature::VerifyParams_u32_u32_f32_f64((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_u32_u32_u32_f32_f64::internal_FromAddress_Isolate_ptr_usize_991b1((*this).isolate_, entry);
        GeneratedCode_u32_u32_u32_f32_f64::CallSandboxed_u32_u32_f32_f64(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn Call_u32_u32_u32_u32(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        CSignature::VerifyParams_u32_u32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_u32_u32_u32_u32_u32::internal_FromAddress_Isolate_ptr_usize_67578((*this).isolate_, entry);
        GeneratedCode_u32_u32_u32_u32_u32::CallSandboxed_u32_u32_u32_u32(&raw mut fn_, args, args_2, args_3, args_4)
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_u32_u32_u32_u32_27_0a47f(
        this: *mut Self,
        args: u32,
        args_2: u32,
        args_3: u32,
    ) -> u32 {
        CSignature::VerifyParams_u32_u32_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_u32_u32_u32_u32::internal_FromAddress_Isolate_ptr_usize_36e7a((*this).isolate_, entry);
        GeneratedCode_u32_u32_u32_u32::internal_CallSandboxed_u32_u32_u32_5a8c9(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn compiler_Call_u32_u32_27_35d9f(this: *mut Self, args: u32) -> u32 {
        CSignature::VerifyParams_u32((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_u32::internal_FromAddress_Isolate_ptr_usize_17e49((*this).isolate_, entry);
        GeneratedCode_u32_u32::internal_CallSandboxed_u32_e5fdd(&raw mut fn_, args)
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
        let entry: usize = ((**(this as *const *const CallHelper_vtable<u32>)).Generate)(this);
        let mut fn_ = GeneratedCode_u32_usize_usize_usize_usize::internal_FromAddress_Isolate_ptr_usize_57347(
            (*this).isolate_,
            entry,
        );
        GeneratedCode_u32_usize_usize_usize_usize::CallSandboxed_usize(&raw mut fn_, args, args_2, args_3, args_4)
    }
}

impl CallHelper<usize> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_03307(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_usize_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_35814(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_963fe(this: *mut Self) -> usize {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_usize::Generate(this as *mut RawMachineAssemblerTester_usize);
        let mut fn_ =
            internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_FromAddress_Isolate_ptr_usize_42632(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_CallSandboxed_27427(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn compiler_Call_usize_usize_27_eb755(this: *mut Self, args: usize) -> usize {
        CSignature::VerifyParams_usize((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_usize::Generate(this as *mut RawMachineAssemblerTester_usize);
        let mut fn_ = GeneratedCode_usize_usize::internal_FromAddress_Isolate_ptr_usize_30eb3((*this).isolate_, entry);
        GeneratedCode_usize_usize::internal_CallSandboxed_usize_741c9(&raw mut fn_, args)
    }
}

impl CallHelper<u16> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_34097(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_u16_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_66864(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_85469(this: *mut Self) -> u16 {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = RawMachineAssemblerTester_u16::Generate(this as *mut RawMachineAssemblerTester_u16);
        let mut fn_ =
            internal_GeneratedCode_f6563::<u16, unsafe fn() -> u16>::internal_FromAddress_Isolate_ptr_usize_cfaf8(
                (*this).isolate_,
                entry,
            );
        internal_GeneratedCode_f6563::<u16, unsafe fn() -> u16>::internal_CallSandboxed_b1177(&raw mut fn_)
    }
}

impl CallHelper<Tagged_Object> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_1a2cf(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_Tagged_Object_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_2b1e6(this: *mut Self) {}

    #[inline]
    pub unsafe fn Call_45(this: *mut Self) -> Tagged_Object {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize =
            RawMachineAssemblerTester_Tagged_Object::Generate(this as *mut RawMachineAssemblerTester_Tagged_Object);
        let mut fn_ =
            internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_FromAddress_Isolate_ptr_usize_42632(
                (*this).isolate_,
                entry,
            );
        Tagged_Object::new_usize(
            internal_GeneratedCode_f6563::<usize, unsafe fn() -> usize>::internal_CallSandboxed_27427(&raw mut fn_),
        )
    }

    #[inline]
    pub unsafe fn Call_i32_45(this: *mut Self, args: i32) -> Tagged_Object {
        CSignature::VerifyParams_i32((*this).csig_);
        let entry: usize =
            RawMachineAssemblerTester_Tagged_Object::Generate(this as *mut RawMachineAssemblerTester_Tagged_Object);
        let mut fn_ = GeneratedCode_usize_i32::internal_FromAddress_Isolate_ptr_usize_c5aee((*this).isolate_, entry);
        Tagged_Object::new_usize(GeneratedCode_usize_i32::internal_CallSandboxed_i32_400d5(&raw mut fn_, args))
    }
}

impl CallHelper<*mut rt::c_void> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_f359a(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_void_ptr_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_bd6f3(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_08f07(this: *mut Self) -> *mut rt::c_void {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize =
            RawMachineAssemblerTester_void_ptr::Generate(this as *mut RawMachineAssemblerTester_void_ptr);
        let mut fn_ = internal_GeneratedCode_f6563::<*mut rt::c_void, unsafe fn() -> *mut rt::c_void>::internal_FromAddress_Isolate_ptr_usize_b87d4((*this).isolate_, entry);
        internal_GeneratedCode_f6563::<*mut rt::c_void, unsafe fn() -> *mut rt::c_void>::internal_CallSandboxed_60827(
            &raw mut fn_,
        )
    }
}

impl CallHelper<()> {
    #[inline]
    pub unsafe fn compiler_ctor_Isolate_ptr_MachineSignature_ptr_ddd10(
        this: *mut Self,
        isolate: *mut Isolate,
        csig: *mut Signature<MachineType>,
    ) {
        (*this).vptr = &raw const CallHelper_void_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig_ = csig;
        (*this).isolate_ = isolate;
    }

    #[inline]
    pub unsafe fn compiler_dtor_86550(this: *mut Self) {}

    #[inline]
    pub unsafe fn compiler_Call_27_c819d(this: *mut Self) {
        CSignature::VerifyParams((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<()>)).Generate)(this);
        let mut fn_ = internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_FromAddress_Isolate_ptr_usize_d2185(
            (*this).isolate_,
            entry,
        );
        internal_GeneratedCode_f6563::<(), unsafe fn()>::internal_CallSandboxed_95b9d(&raw mut fn_);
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
        let entry: usize = ((**(this as *const *const CallHelper_vtable<()>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_void_void_ptr_8696::internal_FromAddress_Isolate_ptr_usize_8cd79((*this).isolate_, entry);
        GeneratedCode_void_void_ptr_8696::internal_CallSandboxed_void_ptr_void_ptr_void_ptr_void_ptr_bad72(
            &raw mut fn_,
            args,
            args_2,
            args_3,
            args_4,
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_void_ptr_27_af372(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        CSignature::VerifyParams_void_ptr_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<()>)).Generate)(this);
        let mut fn_ = GeneratedCode_void_void_ptr_void_ptr_void_ptr::internal_FromAddress_Isolate_ptr_usize_740e1(
            (*this).isolate_,
            entry,
        );
        GeneratedCode_void_void_ptr_void_ptr_void_ptr::internal_CallSandboxed_void_ptr_void_ptr_void_ptr_2c198(
            &raw mut fn_,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_void_ptr_void_ptr_void_ptr_void_ptr_27_9c923(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
    ) {
        CSignature::VerifyParams_void_ptr_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<()>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_void_void_ptr_void_ptr::internal_FromAddress_Isolate_ptr_usize_a6a64((*this).isolate_, entry);
        GeneratedCode_void_void_ptr_void_ptr::internal_CallSandboxed_void_ptr_void_ptr_b0ac2(
            &raw mut fn_,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn compiler_Call_void_ptr_void_ptr_27_ab4e6(this: *mut Self, args: *mut rt::c_void) {
        CSignature::VerifyParams_void_ptr((*this).csig_);
        let entry: usize = ((**(this as *const *const CallHelper_vtable<()>)).Generate)(this);
        let mut fn_ =
            GeneratedCode_void_void_ptr::internal_FromAddress_Isolate_ptr_usize_0e9ad((*this).isolate_, entry);
        GeneratedCode_void_void_ptr::internal_CallSandboxed_void_ptr_cf23d(&raw mut fn_, args);
    }
}

/// A call helper that calls the given code object assuming C calling convention.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRunner_i32 {
    pub base: CallHelper<i32>,
    pub istream_: Handle<InstructionStream>,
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
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        code: DirectHandle<Code>,
        csig: *mut Signature<MachineType>,
    ) {
        CallHelper::<i32>::compiler_ctor_Isolate_ptr_MachineSignature_ptr_5db6a(
            this as *mut CallHelper<i32>,
            isolate,
            csig,
        );
        (*this).base.vptr = &raw const CodeRunner_i32_VTABLE.0.0.slots as *const rt::Table;
        (*this).istream_ = Handle::<InstructionStream>::internal_new_T_Isolate_ptr_8d6f3(
            Code::instruction_stream(code.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            isolate,
        );
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { CallHelper::<i32>::compiler_dtor_3c644(this as *mut CallHelper<i32>); }

    #[inline]
    pub unsafe fn Generate(this: *mut Self) -> usize {
        InstructionStream::instruction_start((*this).istream_.internal_op_arrow_const_e867b().op_arrow())
    }
}
