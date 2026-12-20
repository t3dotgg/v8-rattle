// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/call-tester.h

use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    Call, Call_2, Call_3, Call_4, Call_5, Call_6, Call_7, FromAddress, FromAddress_12, FromAddress_2, FromAddress_3,
    FromAddress_4, FromAddress_5, FromAddress_6, FromAddress_7, FromAddress_8, GeneratedCode, GeneratedCodeIsize,
    GeneratedCodeIsizeF64, GeneratedCodeVoidVoid, GeneratedCodeVoidVoidVoid, GeneratedCodeVoidVoidVoid_2,
    GeneratedCodeVoidVoid_2, GeneratedCode_2, GeneratedCode_3, GeneratedCode_4, GeneratedCode_5, GeneratedCode_6,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::code::Code;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::TaggedObject;
use crate::test_::common::c_signature::{
    CSignature, VerifyParams, VerifyParams_2, VerifyParams_3, VerifyParams_4, VerifyParams_5, VerifyParams_6,
    VerifyParams_7,
};
use crate::test_::unittests::compiler::codegen_tester::{Generate, RawMachineAssemblerTesterVtable};
use crate::test_::unittests::copies::src::execution::simulator::{GeneratedCodeIsizeF64F64, GeneratedCodeVoidVoidI32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper<R> {
    pub vptr: *const rt::Table,
    pub csig: *mut Signature<MachineType>,
    pub isolate: *mut Isolate,
    pub _of: std::marker::PhantomData<R>,
}

impl CallHelper<bool> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_BOOL_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_F64_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<*mut i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_I32_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_isize(this: *mut Self, args: isize) -> i32 {
        CSignature::verify_params_isize((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<i32>)).generate)(this);
        let mut fn_ = <GeneratedCode_4<i32, isize>>::from_address((*this).isolate, entry);
        <GeneratedCode_4<i32, isize>>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_u32(this: *mut Self, args: u32) -> i32 {
        CSignature::verify_params_u32((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<i32>)).generate)(this);
        let mut fn_ = <GeneratedCode_4<i32, u32>>::from_address((*this).isolate, entry);
        <GeneratedCode_4<i32, u32>>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_usize(this: *mut Self, args: usize) -> i32 {
        CSignature::verify_params_usize((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<i32>)).generate)(this);
        let mut fn_ = <GeneratedCode_4<i32, usize>>::from_address((*this).isolate, entry);
        <GeneratedCode_4<i32, usize>>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        CSignature::verify_params_void_void_void((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<i32>)).generate)(this);
        let mut fn_ = GeneratedCodeVoidVoidI32::from_address((*this).isolate, entry);
        GeneratedCodeVoidVoidI32::call_sandboxed(&raw mut fn_, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn call_void_ptr_i32(this: *mut Self, args: *mut rt::c_void) -> i32 {
        CSignature::verify_params_void((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<i32>)).generate)(this);
        let mut fn_ = <GeneratedCode_4<i32, *mut rt::c_void>>::from_address((*this).isolate, entry);
        <GeneratedCode_4<i32, *mut rt::c_void>>::call_sandboxed(&raw mut fn_, args)
    }
}

impl CallHelper<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_ISIZE_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_f64(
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
        CSignature::verify_params_isize_isize_isize_2((*this).csig);
        let entry: usize =
            RawMachineAssemblerTesterVtable::<isize>::generate(this as *mut RawMachineAssemblerTesterVtable<isize>);
        let mut fn_ = GeneratedCodeIsizeF64F64::from_address((*this).isolate, entry);
        GeneratedCodeIsizeF64F64::call_sandboxed(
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
    pub unsafe fn call_isize(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        CSignature::verify_params_isize_isize((*this).csig);
        let entry: usize =
            RawMachineAssemblerTesterVtable::<isize>::generate(this as *mut RawMachineAssemblerTesterVtable<isize>);
        let mut fn_ = GeneratedCodeIsizeF64::from_address((*this).isolate, entry);
        GeneratedCodeIsizeF64::call_sandboxed(&raw mut fn_, args, args_2, args_3)
    }
}

impl CallHelper<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_I16_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_I8_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_U8_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_U32_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_USIZE_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_U16_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<TaggedObject> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_object(this: *mut Self) -> TaggedObject {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry: usize = RawMachineAssemblerTesterVtable::<TaggedObject>::generate(
            this as *mut RawMachineAssemblerTesterVtable<TaggedObject>,
        );
        let mut fn_ = <GeneratedCode_3<usize>>::from_address((*this).isolate, entry);
        TaggedObject::with_o(<GeneratedCode_3<usize>>::call_sandboxed(&raw mut fn_))
    }

    #[inline]
    pub unsafe fn call_i32(this: *mut Self, args: i32) -> TaggedObject {
        CSignature::verify_params_i32((*this).csig);
        let entry: usize = RawMachineAssemblerTesterVtable::<TaggedObject>::generate(
            this as *mut RawMachineAssemblerTesterVtable<TaggedObject>,
        );
        let mut fn_ = <GeneratedCode_4<usize, i32>>::from_address((*this).isolate, entry);
        TaggedObject::with_o(<GeneratedCode_4<usize, i32>>::call_sandboxed(&raw mut fn_, args))
    }
}

impl CallHelper<*mut rt::c_void> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_VOID_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<()> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut Signature<MachineType>) {
        (*this).vptr = &raw const CALL_HELPER_VOID_VTABLE.0.0.slots as *const rt::Table;
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_void(this: *mut Self) {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<()>)).generate)(this);
        let mut fn_ = GeneratedCode_3::<(), unsafe fn()>::from_address((*this).isolate, entry);
        GeneratedCode_3::<(), unsafe fn()>::call_sandboxed_void(&raw mut fn_);
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        CSignature::verify_params_void_void_machine_signature((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<()>)).generate)(this);
        let mut fn_ = GeneratedCodeVoidVoidVoid::from_address((*this).isolate, entry);
        GeneratedCodeVoidVoidVoid::call_sandboxed_void(&raw mut fn_, args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn call_void_2(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        CSignature::verify_params_void_void((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<()>)).generate)(this);
        let mut fn_ = GeneratedCodeVoidVoidVoid_2::from_address((*this).isolate, entry);
        GeneratedCodeVoidVoidVoid_2::call_sandboxed_void(&raw mut fn_, args, args_2, args_3);
    }

    #[inline]
    pub unsafe fn call_void_ptr(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        CSignature::verify_params_void_machine_signature((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<()>)).generate)(this);
        let mut fn_ = GeneratedCodeVoidVoid::from_address((*this).isolate, entry);
        GeneratedCodeVoidVoid::call_sandboxed_void(&raw mut fn_, args, args_2);
    }

    #[inline]
    pub unsafe fn call_void_ptr_void(this: *mut Self, args: *mut rt::c_void) {
        CSignature::verify_params_void((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<()>)).generate)(this);
        let mut fn_ = GeneratedCodeVoidVoid_2::from_address((*this).isolate, entry);
        GeneratedCodeVoidVoid_2::call_sandboxed_void(&raw mut fn_, args);
    }
}

impl<R: Copy> CallHelper<R> {
    #[inline]
    pub unsafe fn call_9<Params0: Copy>(this: *mut Self, args: Params0, args_2: Params0) -> R
    where
        CSignature: VerifyParams_3<Params0, Params0>,
        RawMachineAssemblerTesterVtable<R>: Generate,
        GeneratedCode<R, Params0, Params0, unsafe fn(Params0, Params0) -> R>: FromAddress_6 + Call_5<Params0, R>,
    {
        <CSignature as VerifyParams_3<Params0, Params0>>::verify_params((*this).csig);
        let entry: usize =
            <RawMachineAssemblerTesterVtable<R> as Generate>::generate(this as *mut RawMachineAssemblerTesterVtable<R>);
        let mut fn_ =
            <GeneratedCode<R, Params0, Params0, unsafe fn(Params0, Params0) -> R> as FromAddress_6>::from_address(
                (*this).isolate,
                entry,
            );
        GeneratedCode::<R, Params0, Params0, unsafe fn(Params0, Params0) -> R>::call_sandboxed(
            &raw mut fn_,
            args,
            args_2,
        )
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self) -> R
    where
        RawMachineAssemblerTesterVtable<R>: Generate,
        GeneratedCode_3<R>: FromAddress + Call<R>,
    {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry: usize =
            <RawMachineAssemblerTesterVtable<R> as Generate>::generate(this as *mut RawMachineAssemblerTesterVtable<R>);
        let mut fn_ = <GeneratedCode_3<R> as FromAddress>::from_address((*this).isolate, entry);
        <GeneratedCode_3<R>>::call_sandboxed(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn call_7<Params0: Copy, Params9: Copy>(
        this: *mut Self,
        args: Params0,
        args_2: Params0,
        args_3: Params0,
        args_4: Params0,
        args_5: Params0,
        args_6: Params0,
        args_7: Params0,
        args_8: Params0,
        args_9: Params0,
        args_10: Params9,
    ) -> R
    where
        CSignature: VerifyParams_7<Params0, Params9>,
        RawMachineAssemblerTesterVtable<R>: Generate,
        GeneratedCode_6<R, Params0, Params9>: FromAddress_5 + Call_7<Params0, Params9, R>,
    {
        <CSignature as VerifyParams_7<Params0, Params9>>::verify_params((*this).csig);
        let entry: usize =
            <RawMachineAssemblerTesterVtable<R> as Generate>::generate(this as *mut RawMachineAssemblerTesterVtable<R>);
        let mut fn_ = <GeneratedCode_6<R, Params0, Params9> as FromAddress_5>::from_address((*this).isolate, entry);
        GeneratedCode_6::<R, Params0, Params9>::call_sandboxed(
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
    pub unsafe fn call_3(this: *mut Self, args: R) -> R
    where
        CSignature: VerifyParams<R>,
        RawMachineAssemblerTesterVtable<R>: Generate,
        GeneratedCode_4<R, R, unsafe fn(R) -> R>: FromAddress_8 + Call_2<R, R>,
    {
        <CSignature as VerifyParams<R>>::verify_params((*this).csig);
        let entry: usize =
            <RawMachineAssemblerTesterVtable<R> as Generate>::generate(this as *mut RawMachineAssemblerTesterVtable<R>);
        let mut fn_ = <GeneratedCode_4<R, R, unsafe fn(R) -> R> as FromAddress_8>::from_address((*this).isolate, entry);
        GeneratedCode_4::<R, R, unsafe fn(R) -> R>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> R
    where
        GeneratedCode_3<R>: FromAddress + Call<R>,
    {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<R>)).generate)(this);
        let mut fn_ = <GeneratedCode_3<R> as FromAddress>::from_address((*this).isolate, entry);
        <GeneratedCode_3<R>>::call_sandboxed(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn call_8<Params0: Copy, Params1: Copy, Params2: Copy>(
        this: *mut Self,
        args: Params0,
        args_2: Params1,
        args_3: Params2,
    ) -> R
    where
        CSignature: VerifyParams_4<Params0, Params1, Params2>,
        GeneratedCode_2<R, Params0, Params1, Params2, unsafe fn(Params0, Params1, Params2) -> R>:
            FromAddress_2 + Call_3<Params0, Params1, Params2, R>,
    {
        <CSignature as VerifyParams_4<Params0, Params1, Params2>>::verify_params((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<R>)).generate)(this);
        let mut fn_ = <GeneratedCode_2<R, Params0, Params1, Params2, unsafe fn(Params0, Params1, Params2) -> R> as FromAddress_2>::from_address((*this).isolate, entry);
        GeneratedCode_2::<R, Params0, Params1, Params2, unsafe fn(Params0, Params1, Params2) -> R>::call_sandboxed(
            &raw mut fn_,
            args,
            args_2,
            args_3,
        )
    }

    #[inline]
    pub unsafe fn call_4(this: *mut Self, args: R) -> R
    where
        CSignature: VerifyParams<R>,
        GeneratedCode_4<R, R, unsafe fn(R) -> R>: FromAddress_12 + Call_2<R, R>,
    {
        <CSignature as VerifyParams<R>>::verify_params((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<R>)).generate)(this);
        let mut fn_ =
            <GeneratedCode_4<R, R, unsafe fn(R) -> R> as FromAddress_12>::from_address((*this).isolate, entry);
        GeneratedCode_4::<R, R, unsafe fn(R) -> R>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_5<Params0: Copy, Params2: Copy, Params3: Copy>(
        this: *mut Self,
        args: Params0,
        args_2: Params0,
        args_3: Params2,
        args_4: Params3,
    ) -> R
    where
        CSignature: VerifyParams_2<Params0, Params2, Params3>,
        GeneratedCode_5<R, Params0, Params0, Params2, Params3, unsafe fn(Params0, Params0, Params2, Params3) -> R>:
            FromAddress_3 + Call_4<Params0, Params0, Params2, Params3, R>,
    {
        <CSignature as VerifyParams_2<Params0, Params2, Params3>>::verify_params((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<R>)).generate)(this);
        let mut fn_ = <GeneratedCode_5<
            R,
            Params0,
            Params0,
            Params2,
            Params3,
            unsafe fn(Params0, Params0, Params2, Params3) -> R,
        > as FromAddress_3>::from_address((*this).isolate, entry);
        GeneratedCode_5::<R, Params0, Params0, Params2, Params3, unsafe fn(Params0, Params0, Params2, Params3) -> R>::call_sandboxed(&raw mut fn_, args, args_2, args_3, args_4)
    }
}

impl CallHelper<i32> {
    #[inline]
    pub unsafe fn call_6<Params0: Copy>(this: *mut Self, args: Params0, args_2: Params0) -> i32
    where
        CSignature: VerifyParams_6<Params0>,
        GeneratedCode<i32, Params0, Params0, unsafe fn(Params0, Params0) -> i32>: FromAddress_7 + Call_5<Params0, i32>,
    {
        <CSignature as VerifyParams_6<Params0>>::verify_params((*this).csig);
        let entry: usize = ((**(this as *const *const CallHelper_2<i32>)).generate)(this);
        let mut fn_ =
            <GeneratedCode<i32, Params0, Params0, unsafe fn(Params0, Params0) -> i32> as FromAddress_7>::from_address(
                (*this).isolate,
                entry,
            );
        GeneratedCode::<i32, Params0, Params0, unsafe fn(Params0, Params0) -> i32>::call_sandboxed(
            &raw mut fn_,
            args,
            args_2,
        )
    }
}

impl CallHelper<isize> {
    #[inline]
    pub unsafe fn call_6<Params0: Copy, Params1: Copy, Params10: Copy, Params11: Copy>(
        this: *mut Self,
        args: Params0,
        args_2: Params1,
        args_3: Params0,
        args_4: Params1,
        args_5: Params0,
        args_6: Params1,
        args_7: Params0,
        args_8: Params1,
        args_9: Params0,
        args_10: Params1,
        args_11: Params10,
        args_12: Params11,
        args_13: Params10,
        args_14: Params11,
        args_15: Params10,
        args_16: Params11,
        args_17: Params10,
        args_18: Params11,
        args_19: Params10,
        args_20: Params11,
    ) -> isize
    where
        CSignature: VerifyParams_5<Params0, Params1, Params10, Params11>,
        GeneratedCodeIsize<Params0, Params1, Params10, Params11>:
            FromAddress_4 + Call_6<Params0, Params1, Params10, Params11>,
    {
        <CSignature as VerifyParams_5<Params0, Params1, Params10, Params11>>::verify_params((*this).csig);
        let entry: usize =
            RawMachineAssemblerTesterVtable::<isize>::generate(this as *mut RawMachineAssemblerTesterVtable<isize>);
        let mut fn_ = <GeneratedCodeIsize<Params0, Params1, Params10, Params11> as FromAddress_4>::from_address(
            (*this).isolate,
            entry,
        );
        GeneratedCodeIsize::<Params0, Params1, Params10, Params11>::call_sandboxed(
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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper_2<R> {
    pub destroy: unsafe fn(*mut CallHelper<R>),
    pub delete: unsafe fn(*mut CallHelper<R>),
    pub generate: unsafe fn(*mut CallHelper<R>) -> usize,
    pub _of: std::marker::PhantomData<R>,
}

pub static CALL_HELPER_BOOL_VTABLE: rt::Const<(rt::VTable<CallHelper_2<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<bool> {
        destroy: CallHelper::<bool>::destroy,
        delete: |p0| unsafe {
            CallHelper::<bool>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_F64_VTABLE: rt::Const<(rt::VTable<CallHelper_2<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<f64> {
        destroy: CallHelper::<f64>::destroy,
        delete: |p0| unsafe {
            CallHelper::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_I32_PTR_VTABLE: rt::Const<(rt::VTable<CallHelper_2<*mut i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_2::<*mut i32> {
            destroy: CallHelper::<*mut i32>::destroy,
            delete: |p0| unsafe {
                CallHelper::<*mut i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CALL_HELPER_I32_VTABLE: rt::Const<(rt::VTable<CallHelper_2<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<i32> {
        destroy: CallHelper::<i32>::destroy,
        delete: |p0| unsafe {
            CallHelper::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_ISIZE_VTABLE: rt::Const<(rt::VTable<CallHelper_2<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<isize> {
        destroy: CallHelper::<isize>::destroy,
        delete: |p0| unsafe {
            CallHelper::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_I16_VTABLE: rt::Const<(rt::VTable<CallHelper_2<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<i16> {
        destroy: CallHelper::<i16>::destroy,
        delete: |p0| unsafe {
            CallHelper::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_I8_VTABLE: rt::Const<(rt::VTable<CallHelper_2<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<i8> {
        destroy: CallHelper::<i8>::destroy,
        delete: |p0| unsafe {
            CallHelper::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_U8_VTABLE: rt::Const<(rt::VTable<CallHelper_2<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<u8> {
        destroy: CallHelper::<u8>::destroy,
        delete: |p0| unsafe {
            CallHelper::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_U32_VTABLE: rt::Const<(rt::VTable<CallHelper_2<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<u32> {
        destroy: CallHelper::<u32>::destroy,
        delete: |p0| unsafe {
            CallHelper::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_USIZE_VTABLE: rt::Const<(rt::VTable<CallHelper_2<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<usize> {
        destroy: CallHelper::<usize>::destroy,
        delete: |p0| unsafe {
            CallHelper::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_U16_VTABLE: rt::Const<(rt::VTable<CallHelper_2<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<u16> {
        destroy: CallHelper::<u16>::destroy,
        delete: |p0| unsafe {
            CallHelper::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_OBJECT_VTABLE: rt::Const<(rt::VTable<CallHelper_2<TaggedObject>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_2::<TaggedObject> {
            destroy: CallHelper::<TaggedObject>::destroy,
            delete: |p0| unsafe {
                CallHelper::<TaggedObject>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CALL_HELPER_VOID_PTR_VTABLE: rt::Const<(rt::VTable<CallHelper_2<*mut rt::c_void>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelper_2::<*mut rt::c_void> {
            destroy: CallHelper::<*mut rt::c_void>::destroy,
            delete: |p0| unsafe {
                CallHelper::<*mut rt::c_void>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CALL_HELPER_VOID_VTABLE: rt::Const<(rt::VTable<CallHelper_2<()>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelper_2::<()> {
        destroy: CallHelper::<()>::destroy,
        delete: |p0| unsafe {
            CallHelper::<()>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

/// A call helper that calls the given code object assuming C calling convention.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRunner {
    pub base: CallHelper<i32>,
    pub istream: Handle<InstructionStream>,
}

impl CodeRunner {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        code: DirectHandle<Code>,
        csig: *mut Signature<MachineType>,
    ) {
        CallHelper::<i32>::construct(this as *mut CallHelper<i32>, isolate, csig);
        (*this).base.vptr = &raw const CODE_RUNNER_VTABLE.0.0.slots as *const rt::Table;
        (*this).istream =
            Handle::<InstructionStream>::with_object(Code::instruction_stream(code.arrow().arrow().arrow()), isolate);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { CallHelper::<i32>::destroy(this as *mut CallHelper<i32>); }

    #[inline]
    pub unsafe fn generate(this: *mut Self) -> usize {
        InstructionStream::instruction_start((*this).istream.arrow().arrow())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeRunnerVtable {
    pub destroy: unsafe fn(*mut CodeRunner),
    pub delete: unsafe fn(*mut CodeRunner),
    pub generate: unsafe fn(*mut CodeRunner) -> usize,
}

pub static CODE_RUNNER_VTABLE: rt::Const<(rt::VTable<CodeRunnerVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CodeRunnerVtable {
        destroy: CodeRunner::destroy,
        delete: |p0| unsafe {
            CodeRunner::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: CodeRunner::generate,
    },
},));
