// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/call-tester.h

use crate::src::codegen::signature::MachineSignature;
use crate::src::execution::isolate::Isolate;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "tests")]
use crate::test_::common::c_signature::CSignature;
#[cfg(feature = "unittests")]
use crate::test_::unittests::compiler::codegen_tester::RawMachineAssemblerTester;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::simulator;
#[cfg(not(feature = "libv8.so"))]
use crate::src::execution::simulator::{Call, CallWith10Args, CallWith20Args, CallWithArgs, Call_2, GeneratedCode};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelper<R> {
    pub vptr: Ptr<rt::Table>,
    pub csig: Ptr<MachineSignature>,
    pub isolate: Ptr<Isolate>,
    pub _of: PhantomData<R>,
}

impl<R: Copy> CallHelper<R> {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_2_args_2<Params0: Copy, T: Copy>(&self, args: Params0, args_2: Params0) -> R
    where
        CSignature: VerifyParams_3<Params0, Params0>,
        GeneratedCode<unsafe fn(T, T) -> R>: FromAddress_5 + CallSandboxed<Params0, R>,
    {
        <CSignature as VerifyParams_3<Params0, Params0>>::verify_params(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<R>>().generate();
        let fn_ = <GeneratedCode<unsafe fn(T, T) -> R> as FromAddress_5>::from_address(self.isolate.raw(), entry);
        <GeneratedCode<unsafe fn(T, T) -> R> as CallSandboxed<Params0, R>>::call_sandboxed(&fn_, args, args_2)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2(&self) -> R
    where
        GeneratedCode<unsafe fn() -> R>: simulator::FromAddress + Call<R>,
    {
        CSignature::verify_params_machine_signature(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<R>>().generate();
        let fn_ = <GeneratedCode<unsafe fn() -> R> as simulator::FromAddress>::from_address(self.isolate.raw(), entry);
        fn_.call_sandboxed()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_10_args<Params0: Copy, Params9: Copy>(
        &self,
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
        <CSignature as VerifyParams_7<Params0, Params9>>::verify_params(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<R>>().generate();
        let fn_ = <GeneratedCode<
            unsafe fn(Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params0, Params9) -> R,
        > as FromAddress_4>::from_address(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_10_args(args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_arg_2(&self, args: R) -> R
    where
        CSignature: VerifyParams<R>,
        GeneratedCode<unsafe fn(R) -> R>: FromAddress_7 + CallWithArgs<R, R>,
    {
        <CSignature as VerifyParams<R>>::verify_params(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<R>>().generate();
        let fn_ = <GeneratedCode<unsafe fn(R) -> R> as FromAddress_7>::from_address(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_arg(args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self) -> R
    where
        GeneratedCode<unsafe fn() -> R>: simulator::FromAddress + Call<R>,
    {
        CSignature::verify_params_machine_signature(self.csig);
        let entry = self.generate();
        let fn_ = <GeneratedCode<unsafe fn() -> R> as simulator::FromAddress>::from_address(self.isolate.raw(), entry);
        fn_.call_sandboxed()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_3_args<Params0: Copy, Params1: Copy, Params2: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        args: Params0,
        args_2: Params1,
        args_3: Params2,
    ) -> R
    where
        CSignature: VerifyParams_4<Params0, Params1, Params2>,
        GeneratedCode<unsafe fn(T, U, V) -> R>: FromAddress + CallSandboxedI32<Params0, Params1, Params2, R>,
    {
        <CSignature as VerifyParams_4<Params0, Params1, Params2>>::verify_params(self.csig);
        let entry = self.generate();
        let fn_ = <GeneratedCode<unsafe fn(T, U, V) -> R> as FromAddress>::from_address(self.isolate.raw(), entry);
        <GeneratedCode<unsafe fn(T, U, V) -> R> as CallSandboxedI32<Params0, Params1, Params2, R>>::call_sandboxed(
            &fn_, args, args_2, args_3,
        )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_arg(&self, args: R) -> R
    where
        CSignature: VerifyParams<R>,
        GeneratedCode<unsafe fn(R) -> R>: FromAddress_8 + CallWithArgs<R, R>,
    {
        <CSignature as VerifyParams<R>>::verify_params(self.csig);
        let entry = self.generate();
        let fn_ = <GeneratedCode<unsafe fn(R) -> R> as FromAddress_8>::from_address(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_arg(args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_4_args<Params0: Copy, Params2: Copy, Params3: Copy, T: Copy, U: Copy, V: Copy>(
        &self,
        args: Params0,
        args_2: Params0,
        args_3: Params2,
        args_4: Params3,
    ) -> R
    where
        CSignature: VerifyParams_2<Params0, Params2, Params3>,
        GeneratedCode<unsafe fn(T, T, U, V) -> R>:
            FromAddress_2 + CallSandboxedWith2Args<Params0, Params0, Params2, Params3, R>,
    {
        <CSignature as VerifyParams_2<Params0, Params2, Params3>>::verify_params(self.csig);
        let entry = self.generate();
        let fn_ = <GeneratedCode<unsafe fn(T, T, U, V) -> R> as FromAddress_2>::from_address(self.isolate.raw(), entry);
        <GeneratedCode<unsafe fn(T, T, U, V) -> R> as CallSandboxedWith2Args<Params0, Params0, Params2, Params3, R>>::call_sandboxed(&fn_, args, args_2, args_3, args_4)
    }

    #[inline(always)]
    pub unsafe fn generate(&self) -> usize { ((*self.p().cast::<Ptr<CallHelperVtable<R>>>()).generate)(self.p().raw()) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> CallHelper<Ptr<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_3(&self) -> Ptr<T>
    where
        GeneratedCode<unsafe fn() -> *mut T>: FromAddress_9 + Call_2<T>,
    {
        CSignature::verify_params_machine_signature(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<Ptr<T>>>().generate();
        let fn_ = <GeneratedCode<unsafe fn() -> *mut T> as FromAddress_9>::from_address(self.isolate.raw(), entry);
        fn_.call_sandboxed_2()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CallHelper<i32> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_2_args<Params0: Copy, T: Copy>(&self, args: Params0, args_2: Params0) -> i32
    where
        CSignature: VerifyParams_6<Params0>,
        GeneratedCode<unsafe fn(T, T) -> i32>: FromAddress_6 + CallSandboxed<Params0, i32>,
    {
        <CSignature as VerifyParams_6<Params0>>::verify_params(self.csig);
        let entry = self.generate();
        let fn_ = <GeneratedCode<unsafe fn(T, T) -> i32> as FromAddress_6>::from_address(self.isolate.raw(), entry);
        <GeneratedCode<unsafe fn(T, T) -> i32> as CallSandboxed<Params0, i32>>::call_sandboxed(&fn_, args, args_2)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl CallHelper<isize> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_with_20_args<Params0: Copy, Params1: Copy, Params10: Copy, Params11: Copy>(
        &self,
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
        <CSignature as VerifyParams_5<Params0, Params1, Params10, Params11>>::verify_params(self.csig);
        let entry = self.p().cast::<RawMachineAssemblerTester<isize>>().generate();
        let fn_ = <GeneratedCode<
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
        > as FromAddress_3>::from_address(self.isolate.raw(), entry);
        fn_.call_sandboxed_with_20_args(
            args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12, args_13,
            args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallHelperVtable<R> {
    pub destroy: unsafe fn(*mut CallHelper<R>),
    pub delete: unsafe fn(*mut CallHelper<R>),
    pub generate: unsafe fn(*mut CallHelper<R>) -> usize,
    pub _of: PhantomData<R>,
}

pub trait FromAddress_5: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_4: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_7: Sized {
    unsafe fn from_address(isolate: *mut Isolate, addr: usize) -> Self;
}

pub trait FromAddress_9: Sized {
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

pub trait CallSandboxed<Args0, Return>: Sized {
    unsafe fn call_sandboxed(&self, args: Args0, args_2: Args0) -> Return;
}

pub trait CallSandboxedI32<Args0, Args1, Args2, Return>: Sized {
    unsafe fn call_sandboxed(&self, args: Args0, args_2: Args1, args_3: Args2) -> Return;
}

pub trait CallSandboxedWith2Args<Args0, Args1, Args2, Args3, Return>: Sized {
    unsafe fn call_sandboxed(&self, args: Args0, args_2: Args1, args_3: Args2, args_4: Args3) -> Return;
}

pub trait VerifyParams_5<Params0, Params1, Params10, Params11>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams_7<Params0, Params9>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams_2<Params0, Params2, Params3>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams_3<Params0, Params1>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams<Params0>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams_6<Params0>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}

pub trait VerifyParams_4<Params0, Params1, Params2>: Sized {
    unsafe fn verify_params(sig: Ptr<MachineSignature>);
}
