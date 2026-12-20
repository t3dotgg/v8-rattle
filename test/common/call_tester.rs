// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/call-tester.h

use crate::src::codegen::signature::MachineSignature;
use crate::src::execution::simulator;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::simulator::{
    Call, CallWith10Args, CallWith20Args, CallWith2Args, CallWith3Args, CallWith4Args, CallWithArgs, GeneratedCode,
    GeneratedCodeF64IsizeIsize_3, GeneratedCodeVoidVoid,
};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::code::Code;
use crate::src::objects::instruction_stream::InstructionStream;
use crate::src::objects::tagged::TaggedObject;
use crate::test_::common::c_signature::CSignature;
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper<R> {
    pub vptr: *const rt::Table,
    pub csig: *mut MachineSignature,
    pub isolate: *mut Isolate,
    pub _of: std::marker::PhantomData<R>,
}

impl CallHelper<bool> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_BOOL_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<f64> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_F64_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<*mut i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_I32_PTR_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<i32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_I32_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_isize(this: *mut Self, args: isize) -> i32 {
        CSignature::verify_params_isize((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn(isize) -> i32>::from_address_i32_usize_isize((*this).isolate, entry);
        GeneratedCode::<unsafe fn(isize) -> i32>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_u32(this: *mut Self, args: u32) -> i32 {
        CSignature::verify_params_u32((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn(u32) -> i32>::from_address_i32_usize_u32((*this).isolate, entry);
        GeneratedCode::<unsafe fn(u32) -> i32>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_usize(this: *mut Self, args: usize) -> i32 {
        CSignature::verify_params_usize((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn(usize) -> i32>::from_address_i32_usize_usize((*this).isolate, entry);
        GeneratedCode::<unsafe fn(usize) -> i32>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr_ptr(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        CSignature::verify_params_void_void_void((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCodeVoidVoid::from_address_i32_void_void((*this).isolate, entry);
        GeneratedCodeVoidVoid::call_sandboxed_i32_void(&raw mut fn_, args, args_2, args_3, args_4, args_5)
    }

    #[inline]
    pub unsafe fn call_void_ptr_i32(this: *mut Self, args: *mut rt::c_void) -> i32 {
        CSignature::verify_params_void((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ =
            GeneratedCode::<unsafe fn(*mut rt::c_void) -> i32>::from_address_i32_usize_void((*this).isolate, entry);
        GeneratedCode::<unsafe fn(*mut rt::c_void) -> i32>::call_sandboxed(&raw mut fn_, args)
    }
}

impl CallHelper<isize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_ISIZE_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_isize_f64(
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
        let entry = RawMachineAssemblerTester::<isize>::generate(this as *mut RawMachineAssemblerTester<isize>);
        let mut fn_ = GeneratedCodeF64IsizeIsize_3::from_address_isize_isize_isolate((*this).isolate, entry);
        GeneratedCodeF64IsizeIsize_3::call_sandboxed_isize(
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
    pub unsafe fn call_isize_isize(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        CSignature::verify_params_isize_isize((*this).csig);
        let entry = RawMachineAssemblerTester::<isize>::generate(this as *mut RawMachineAssemblerTester<isize>);
        let mut fn_ =
            GeneratedCode::<unsafe fn(isize, f64, isize) -> isize>::from_address_isize_isize((*this).isolate, entry);
        GeneratedCode::<unsafe fn(isize, f64, isize) -> isize>::call_sandboxed_4(&raw mut fn_, args, args_2, args_3)
    }
}

impl CallHelper<i16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_I16_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<i8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_I8_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<u8> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_U8_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<u32> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_U32_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_USIZE_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<u16> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_U16_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<TaggedObject> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_OBJECT_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_object(this: *mut Self) -> TaggedObject {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry =
            RawMachineAssemblerTester::<TaggedObject>::generate(this as *mut RawMachineAssemblerTester<TaggedObject>);
        let mut fn_ = GeneratedCode::<unsafe fn() -> usize>::from_address_usize_isolate((*this).isolate, entry);
        TaggedObject::with_o(GeneratedCode::<unsafe fn() -> usize>::call_sandboxed_2(&raw mut fn_))
    }

    #[inline]
    pub unsafe fn call_i32(this: *mut Self, args: i32) -> TaggedObject {
        CSignature::verify_params_i32((*this).csig);
        let entry =
            RawMachineAssemblerTester::<TaggedObject>::generate(this as *mut RawMachineAssemblerTester<TaggedObject>);
        let mut fn_ = GeneratedCode::<unsafe fn(i32) -> usize>::from_address_usize_i32((*this).isolate, entry);
        TaggedObject::with_o(GeneratedCode::<unsafe fn(i32) -> usize>::call_sandboxed(&raw mut fn_, args))
    }
}

impl CallHelper<*mut rt::c_void> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_VOID_PTR_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
}

impl CallHelper<()> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, csig: *mut MachineSignature) {
        (*this).vptr = rt::table!(CALL_HELPER_VOID_VTABLE);
        (*this).csig = csig;
        (*this).isolate = isolate;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn call_void(this: *mut Self) {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn()>::from_address_void((*this).isolate, entry);
        GeneratedCode::<unsafe fn()>::call_sandboxed_void(&raw mut fn_);
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr_ptr(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        CSignature::verify_params_void_void_machine_signature((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>::from_address_void_void_void((*this).isolate, entry);
        GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>::call_sandboxed_void_void_void(&raw mut fn_, args, args_2, args_3, args_4);
    }

    #[inline]
    pub unsafe fn call_void_ptr_void_ptr(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        CSignature::verify_params_void_void((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>::from_address_void_void_isolate((*this).isolate, entry);
        GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>::call_sandboxed_void_void_void_2(
            &raw mut fn_,
            args,
            args_2,
            args_3,
        );
    }

    #[inline]
    pub unsafe fn call_void_2(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        CSignature::verify_params_void_machine_signature((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void)>::from_address_void_isolate(
            (*this).isolate,
            entry,
        );
        GeneratedCode::<unsafe fn(*mut rt::c_void, *mut rt::c_void)>::call_sandboxed_void_void_void_3(
            &raw mut fn_,
            args,
            args_2,
        );
    }

    #[inline]
    pub unsafe fn call_void_ptr_void(this: *mut Self, args: *mut rt::c_void) {
        CSignature::verify_params_void((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = GeneratedCode::<unsafe fn(*mut rt::c_void)>::from_address_void_usize((*this).isolate, entry);
        GeneratedCode::<unsafe fn(*mut rt::c_void)>::call_sandboxed_void_void(&raw mut fn_, args);
    }
}

impl<R: Copy> CallHelper<R> {
    #[inline]
    pub unsafe fn call_9<Params0: Copy>(this: *mut Self, args: Params0, args_2: Params0) -> R
    where
        CSignature: VerifyParams_3<Params0, Params0>,
        GeneratedCode<unsafe fn(Params0, Params0) -> R>: FromAddress_5 + CallWith2Args<Params0, R>,
    {
        <CSignature as VerifyParams_3<Params0, Params0>>::verify_params((*this).csig);
        let entry = RawMachineAssemblerTester::<R>::generate(this as *mut RawMachineAssemblerTester<R>);
        let mut fn_ =
            <GeneratedCode<unsafe fn(Params0, Params0) -> R> as FromAddress_5>::from_address((*this).isolate, entry);
        GeneratedCode::<unsafe fn(Params0, Params0) -> R>::call_sandboxed_3(&raw mut fn_, args, args_2)
    }

    #[inline]
    pub unsafe fn call_2(this: *mut Self) -> R
    where
        GeneratedCode<unsafe fn() -> R>: simulator::FromAddress + Call<R>,
    {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry = RawMachineAssemblerTester::<R>::generate(this as *mut RawMachineAssemblerTester<R>);
        let mut fn_ = <GeneratedCode<unsafe fn() -> R> as simulator::FromAddress>::from_address((*this).isolate, entry);
        GeneratedCode::<unsafe fn() -> R>::call_sandboxed_2(&raw mut fn_)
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
        GeneratedCode<
            unsafe fn(Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params9) -> R,
        >: FromAddress_4 + CallWith10Args<Params0, Params9, R>,
    {
        <CSignature as VerifyParams_7<Params0, Params9>>::verify_params((*this).csig);
        let entry = RawMachineAssemblerTester::<R>::generate(this as *mut RawMachineAssemblerTester<R>);
        let mut fn_ = <GeneratedCode<
            unsafe fn(Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params9) -> R,
        > as FromAddress_4>::from_address((*this).isolate, entry);
        GeneratedCode::<
            unsafe fn(Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params9) -> R,
        >::call_sandboxed_7(
            &raw mut fn_, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10
        )
    }

    #[inline]
    pub unsafe fn call_4(this: *mut Self, args: R) -> R
    where
        CSignature: VerifyParams<R>,
        GeneratedCode<unsafe fn(R) -> R>: FromAddress_7 + CallWithArgs<R, R>,
    {
        <CSignature as VerifyParams<R>>::verify_params((*this).csig);
        let entry = RawMachineAssemblerTester::<R>::generate(this as *mut RawMachineAssemblerTester<R>);
        let mut fn_ = <GeneratedCode<unsafe fn(R) -> R> as FromAddress_7>::from_address((*this).isolate, entry);
        GeneratedCode::<unsafe fn(R) -> R>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call(this: *mut Self) -> R
    where
        GeneratedCode<unsafe fn() -> R>: simulator::FromAddress + Call<R>,
    {
        CSignature::verify_params_machine_signature((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = <GeneratedCode<unsafe fn() -> R> as simulator::FromAddress>::from_address((*this).isolate, entry);
        GeneratedCode::<unsafe fn() -> R>::call_sandboxed_2(&raw mut fn_)
    }

    #[inline]
    pub unsafe fn call_5<Params0: Copy, Params1: Copy, Params2: Copy>(
        this: *mut Self,
        args: Params0,
        args_2: Params1,
        args_3: Params2,
    ) -> R
    where
        CSignature: VerifyParams_4<Params0, Params1, Params2>,
        GeneratedCode<unsafe fn(Params0, Params1, Params2) -> R>:
            FromAddress + CallWith3Args<Params0, Params1, Params2, R>,
    {
        <CSignature as VerifyParams_4<Params0, Params1, Params2>>::verify_params((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = <GeneratedCode<unsafe fn(Params0, Params1, Params2) -> R> as FromAddress>::from_address(
            (*this).isolate,
            entry,
        );
        GeneratedCode::<unsafe fn(Params0, Params1, Params2) -> R>::call_sandboxed_4(&raw mut fn_, args, args_2, args_3)
    }

    #[inline]
    pub unsafe fn call_3(this: *mut Self, args: R) -> R
    where
        CSignature: VerifyParams<R>,
        GeneratedCode<unsafe fn(R) -> R>: FromAddress_8 + CallWithArgs<R, R>,
    {
        <CSignature as VerifyParams<R>>::verify_params((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ = <GeneratedCode<unsafe fn(R) -> R> as FromAddress_8>::from_address((*this).isolate, entry);
        GeneratedCode::<unsafe fn(R) -> R>::call_sandboxed(&raw mut fn_, args)
    }

    #[inline]
    pub unsafe fn call_8<Params0: Copy, Params2: Copy, Params3: Copy>(
        this: *mut Self,
        args: Params0,
        args_2: Params0,
        args_3: Params2,
        args_4: Params3,
    ) -> R
    where
        CSignature: VerifyParams_2<Params0, Params2, Params3>,
        GeneratedCode<unsafe fn(Params0, Params0, Params2, Params3) -> R>:
            FromAddress_2 + CallWith4Args<Params0, Params0, Params2, Params3, R>,
    {
        <CSignature as VerifyParams_2<Params0, Params2, Params3>>::verify_params((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ =
            <GeneratedCode<unsafe fn(Params0, Params0, Params2, Params3) -> R> as FromAddress_2>::from_address(
                (*this).isolate,
                entry,
            );
        GeneratedCode::<unsafe fn(Params0, Params0, Params2, Params3) -> R>::call_sandboxed_5(
            &raw mut fn_,
            args,
            args_2,
            args_3,
            args_4,
        )
    }

    #[inline(always)]
    pub unsafe fn generate(this: *mut Self) -> usize {
        ((**(this as *const *const CallHelperVtable<R>)).generate)(this)
    }
}

impl CallHelper<i32> {
    #[inline]
    pub unsafe fn call_6<Params0: Copy>(this: *mut Self, args: Params0, args_2: Params0) -> i32
    where
        CSignature: VerifyParams_6<Params0>,
        GeneratedCode<unsafe fn(Params0, Params0) -> i32>: FromAddress_6 + CallWith2Args<Params0, i32>,
    {
        <CSignature as VerifyParams_6<Params0>>::verify_params((*this).csig);
        let entry = Self::generate(this);
        let mut fn_ =
            <GeneratedCode<unsafe fn(Params0, Params0) -> i32> as FromAddress_6>::from_address((*this).isolate, entry);
        GeneratedCode::<unsafe fn(Params0, Params0) -> i32>::call_sandboxed_3(&raw mut fn_, args, args_2)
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
        GeneratedCode<
            unsafe fn(
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
            ) -> isize,
        >: FromAddress_3 + CallWith20Args<Params0, Params1, Params10, Params11>,
    {
        <CSignature as VerifyParams_5<Params0, Params1, Params10, Params11>>::verify_params((*this).csig);
        let entry = RawMachineAssemblerTester::<isize>::generate(this as *mut RawMachineAssemblerTester<isize>);
        let mut fn_ = <GeneratedCode<
            unsafe fn(
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
            ) -> isize,
        > as FromAddress_3>::from_address((*this).isolate, entry);
        GeneratedCode::<
            unsafe fn(
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params0,
                Params1,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
                Params10,
                Params11,
            ) -> isize,
        >::call_sandboxed_6(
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
pub struct CallHelperVtable<R> {
    pub destroy: unsafe fn(*mut CallHelper<R>),
    pub delete: unsafe fn(*mut CallHelper<R>),
    pub generate: unsafe fn(*mut CallHelper<R>) -> usize,
    pub _of: std::marker::PhantomData<R>,
}

pub static CALL_HELPER_BOOL_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<bool>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<bool> {
        destroy: CallHelper::<bool>::destroy,
        delete: |p0| unsafe {
            CallHelper::<bool>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_F64_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<f64> {
        destroy: CallHelper::<f64>::destroy,
        delete: |p0| unsafe {
            CallHelper::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_I32_PTR_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<*mut i32>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelperVtable::<*mut i32> {
            destroy: CallHelper::<*mut i32>::destroy,
            delete: |p0| unsafe {
                CallHelper::<*mut i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CALL_HELPER_I32_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<i32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<i32> {
        destroy: CallHelper::<i32>::destroy,
        delete: |p0| unsafe {
            CallHelper::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_ISIZE_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<isize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<isize> {
        destroy: CallHelper::<isize>::destroy,
        delete: |p0| unsafe {
            CallHelper::<isize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_I16_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<i16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<i16> {
        destroy: CallHelper::<i16>::destroy,
        delete: |p0| unsafe {
            CallHelper::<i16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_I8_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<i8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<i8> {
        destroy: CallHelper::<i8>::destroy,
        delete: |p0| unsafe {
            CallHelper::<i8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_U8_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<u8>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<u8> {
        destroy: CallHelper::<u8>::destroy,
        delete: |p0| unsafe {
            CallHelper::<u8>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_U32_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<u32>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<u32> {
        destroy: CallHelper::<u32>::destroy,
        delete: |p0| unsafe {
            CallHelper::<u32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_USIZE_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<usize>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<usize> {
        destroy: CallHelper::<usize>::destroy,
        delete: |p0| unsafe {
            CallHelper::<usize>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_U16_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<u16>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<u16> {
        destroy: CallHelper::<u16>::destroy,
        delete: |p0| unsafe {
            CallHelper::<u16>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub static CALL_HELPER_OBJECT_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<TaggedObject>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelperVtable::<TaggedObject> {
            destroy: CallHelper::<TaggedObject>::destroy,
            delete: |p0| unsafe {
                CallHelper::<TaggedObject>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CALL_HELPER_VOID_PTR_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<*mut rt::c_void>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: CallHelperVtable::<*mut rt::c_void> {
            destroy: CallHelper::<*mut rt::c_void>::destroy,
            delete: |p0| unsafe {
                CallHelper::<*mut rt::c_void>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            generate: |p0| rt::pure_virtual(),
            _of: std::marker::PhantomData,
        },
    },));

pub static CALL_HELPER_VOID_VTABLE: rt::Const<(rt::VTable<CallHelperVtable<()>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CallHelperVtable::<()> {
        destroy: CallHelper::<()>::destroy,
        delete: |p0| unsafe {
            CallHelper::<()>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        generate: |p0| rt::pure_virtual(),
        _of: std::marker::PhantomData,
    },
},));

pub trait FromAddress_5: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_4: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_7: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_6: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_8: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_2: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_3: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait VerifyParams_5<Params0, Params1, Params10, Params11>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams_7<Params0, Params9>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams_2<Params0, Params2, Params3>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams_3<Params0, Params1>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams<Params0>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams_6<Params0>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

pub trait VerifyParams_4<Params0, Params1, Params2>: Sized {
    unsafe fn verify_params(sig: *mut MachineSignature);
}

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
        csig: *mut MachineSignature,
    ) {
        CallHelper::<i32>::construct(this as *mut CallHelper<i32>, isolate, csig);
        (*this).base.vptr = rt::table!(CODE_RUNNER_VTABLE);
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
