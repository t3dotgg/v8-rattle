// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/c-wasm-entry-unittest.cc

use crate::lib::__functional::function::{__Cr_function_8eaa9, __Cr_function_efde5, __Cr_function_fn_1fac5};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_e021_9e021, make_unique_T_712, unique_ptr_006b, unique_ptr_20eb, unique_ptr_5c31, unique_ptr_82c3,
    unique_ptr_8739,
};
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::base::logging::{V8_Fatal, base_CmpEQImpl_T_T_424_52daf};
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::numerics::safe_conversions::IsValueInRangeForNumericType_isize_f64;
use crate::src::compiler::wasm_compiler::CompileCWasmEntry;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::copies::base::overflowing_math::{AddWithWraparound_i32, MulWithWraparound_i32};
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::code::Code;
use crate::src::objects::objects::Object;
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_objects::WasmInstanceObject;
use crate::src::wasm::wasm_opcodes::{
    kExprF64Add, kExprF64Const, kExprF64ConvertF32, kExprF64Mul, kExprF64SConvertI32, kExprF64SConvertI64, kExprI32Add,
    kExprI32Const, kExprI32Mul, kExprI64SConvertF64, kExprLocalGet,
};
use crate::test_::common::value_helper::{FloatCompareWrapper, ValueHelper};
use crate::test_::common::wasm::wasm_run_utils::{TestingModuleBuilder, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_e87b;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_WasmExecutionTestBase;
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_f64_f64_f64, WasmRunner_f64_i32_isize_f32_f64, wasm_WasmRunner_97b6d,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

// *
// We test the interface from C to compiled wasm code by generating a wasm
// function, creating a corresponding signature, compiling the c wasm entry for
// that signature, and then calling that entry using different test values.
// The result is compared against the expected result, computed from a lambda
// passed to the CWasmEntryArgTester.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_f64_f64_f64 {
    pub runner_: WasmRunner_f64_f64_f64,
    pub expected_fn_: __Cr_function_fn_1fac5,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle<Code>,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester_f64_f64_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester_f64_f64_f64) { CWasmEntryArgTester_f64_f64_f64::dtor(this) }
}

impl CWasmEntryArgTester_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_1fac5::__Cr_dtor_14a8e(&raw mut (*this).expected_fn_);
        WasmRunner_f64_f64_f64::dtor(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut __Cr_function_fn_1fac5,
    ) {
        WasmRunner_f64_f64_f64::wasm_ctor_TestExecutionTier_91_d5d66(
            &raw mut (*this).runner_,
            test_execution_tier::kTurbofan,
        );
        (*this).expected_fn_ = __Cr_function_fn_1fac5::__Cr_new_function_fn_ref_5a9db(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_f64_f64(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle::<Code>::new();
        rt::local!(code, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(code, wasm_function_bytes);
        let _code = rt::guard(code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_JsType::data(code),
            vector_JsType::data(code).add(vector_JsType::size(code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_f64_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f64, rest: f64) {
        CWasmArgumentsPacker::Push::<f64>(packer, first);
        Self::WriteToBuffer_f64(this, packer, rest);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f64) {
        CWasmArgumentsPacker::Push::<f64>(packer, first);
    }

    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: f64, args_2: f64) {
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_f64_f64(this, packer, args, args_2);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base)),
        );
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle::<Code>::internal_new_T_674_f08ef((*this).c_wasm_entry_),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), wasm_call_target);
        rt::check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base)),
            V8_Fatal,
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::Reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::Pop::<f64>(packer);
        let expected = __Cr_function_fn_1fac5::__Cr_call_T_T_const_041fd(&raw const (*this).expected_fn_, args, args_2);
        let _cmp = CmpEQImpl_e87b(FloatCompareWrapper::<f64>::new(expected), FloatCompareWrapper::<f64>::new(result));
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester<ReturnType, Args0> {
    pub runner_: wasm_WasmRunner_97b6d<ReturnType, Args0>,
    pub expected_fn_: __Cr_function_8eaa9<Args0, ReturnType>,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle<Code>,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester<f64, f32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester<f64, f32>) {
        CWasmEntryArgTester::<f64, f32>::local_dtor_c241a(this)
    }
}

impl CWasmEntryArgTester<f64, f32> {
    #[inline]
    pub unsafe fn local_dtor_c241a(this: *mut Self) {
        __Cr_function_8eaa9::<f32, f64>::__Cr_dtor_e8e8d(&raw mut (*this).expected_fn_);
        wasm_WasmRunner_97b6d::<f64, f32>::dtor(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn local_ctor_initializer_list_u8_function_fn_a9499(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut __Cr_function_8eaa9<f32, f64>,
    ) {
        wasm_WasmRunner_97b6d::<f64, f32>::wasm_ctor_TestExecutionTier_91_00076(
            &raw mut (*this).runner_,
            test_execution_tier::kTurbofan,
        );
        (*this).expected_fn_ = __Cr_function_8eaa9::<f32, f64>::__Cr_new_function_fn_ref_cf8be(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_f32(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle::<Code>::new();
        rt::local!(code, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(code, wasm_function_bytes);
        let _code = rt::guard(code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_JsType::data(code),
            vector_JsType::data(code).add(vector_JsType::size(code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_f64_i32_isize_f32_f64 {
    pub runner_: WasmRunner_f64_i32_isize_f32_f64,
    pub expected_fn_: __Cr_function_efde5<i32>,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle<Code>,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester_f64_i32_isize_f32_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester_f64_i32_isize_f32_f64) {
        CWasmEntryArgTester_f64_i32_isize_f32_f64::dtor(this)
    }
}

impl CWasmEntryArgTester_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        <__Cr_function_efde5<i32>>::__Cr_dtor_d8618(&raw mut (*this).expected_fn_);
        WasmRunner_f64_i32_isize_f32_f64::dtor(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut __Cr_function_efde5<i32>,
    ) {
        WasmRunner_f64_i32_isize_f32_f64::wasm_ctor_TestExecutionTier_91_58619(
            &raw mut (*this).runner_,
            test_execution_tier::kTurbofan,
        );
        (*this).expected_fn_ = <__Cr_function_efde5<i32>>::new(expected_fn);
        (*this).sig_ = WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_i32_isize_f32_f64(
            &raw mut (*this).runner_.base.base,
        ));
        (*this).c_wasm_entry_ = Handle::<Code>::new();
        rt::local!(code, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(code, wasm_function_bytes);
        let _code = rt::guard(code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_JsType::data(code),
            vector_JsType::data(code).add(vector_JsType::size(code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f64) {
        CWasmArgumentsPacker::Push::<f64>(packer, first);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_f32_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f32, rest: f64) {
        CWasmArgumentsPacker::Push::<f32>(packer, first);
        Self::WriteToBuffer_f64(this, packer, rest);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_i32_isize_f32_f64(
        this: *mut Self,
        packer: *mut CWasmArgumentsPacker,
        first: i32,
        rest: isize,
        rest_4: f32,
        rest_5: f64,
    ) {
        CWasmArgumentsPacker::Push::<i32>(packer, first);
        Self::WriteToBuffer_isize_f32_f64(this, packer, rest, rest_4, rest_5);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_isize_f32_f64(
        this: *mut Self,
        packer: *mut CWasmArgumentsPacker,
        first: isize,
        rest: f32,
        rest_4: f64,
    ) {
        CWasmArgumentsPacker::Push::<isize>(packer, first);
        Self::WriteToBuffer_f32_f64(this, packer, rest, rest_4);
    }

    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: i32, args_2: isize, args_3: f32, args_4: f64) {
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_i32_isize_f32_f64(this, packer, args, args_2, args_3, args_4);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base)),
        );
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle::<Code>::internal_new_T_674_f08ef((*this).c_wasm_entry_),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), wasm_call_target);
        rt::check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base)),
            V8_Fatal,
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::Reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::Pop::<f64>(packer);
        let expected = <__Cr_function_efde5<i32>>::call(&raw const (*this).expected_fn_, args, args_2, args_3, args_4);
        let _cmp = CmpEQImpl_e87b(FloatCompareWrapper::<f64>::new(expected), FloatCompareWrapper::<f64>::new(result));
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl rt::Destroy for CWasmEntryArgTester<f64, isize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester<f64, isize>) {
        CWasmEntryArgTester::<f64, isize>::local_dtor_279c6(this)
    }
}

impl CWasmEntryArgTester<f64, isize> {
    #[inline]
    pub unsafe fn local_dtor_279c6(this: *mut Self) {
        __Cr_function_8eaa9::<isize, f64>::__Cr_dtor_b3234(&raw mut (*this).expected_fn_);
        wasm_WasmRunner_97b6d::<f64, isize>::dtor(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn local_ctor_initializer_list_u8_function_fn_e05b5(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut __Cr_function_8eaa9<isize, f64>,
    ) {
        wasm_WasmRunner_97b6d::<f64, isize>::wasm_ctor_TestExecutionTier_91_38060(
            &raw mut (*this).runner_,
            test_execution_tier::kTurbofan,
        );
        (*this).expected_fn_ = __Cr_function_8eaa9::<isize, f64>::__Cr_new_function_fn_ref_469eb(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_isize(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle::<Code>::new();
        rt::local!(code, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(code, wasm_function_bytes);
        let _code = rt::guard(code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_JsType::data(code),
            vector_JsType::data(code).add(vector_JsType::size(code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

impl rt::Destroy for CWasmEntryArgTester<i32, i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester<i32, i32>) {
        CWasmEntryArgTester::<i32, i32>::local_dtor_53fe3(this)
    }
}

impl CWasmEntryArgTester<i32, i32> {
    #[inline]
    pub unsafe fn local_dtor_53fe3(this: *mut Self) {
        __Cr_function_8eaa9::<i32, i32>::__Cr_dtor_a2574(&raw mut (*this).expected_fn_);
        wasm_WasmRunner_97b6d::<i32, i32>::dtor(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn local_ctor_initializer_list_u8_function_fn_f6f51(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut __Cr_function_8eaa9<i32, i32>,
    ) {
        wasm_WasmRunner_97b6d::<i32, i32>::wasm_ctor_TestExecutionTier_91_7322b(
            &raw mut (*this).runner_,
            test_execution_tier::kTurbofan,
        );
        (*this).expected_fn_ = __Cr_function_8eaa9::<i32, i32>::__Cr_new_function_fn_ref_757c0(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_i32_i32(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle::<Code>::new();
        rt::local!(code, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(code, wasm_function_bytes);
        let _code = rt::guard(code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_JsType::data(code),
            vector_JsType::data(code).add(vector_JsType::size(code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }

    #[inline]
    pub unsafe fn CheckCall_i32(this: *mut Self, args: i32) {
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base)),
        );
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle::<Code>::internal_new_T_674_f08ef((*this).c_wasm_entry_),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), wasm_call_target);
        rt::check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base)),
            V8_Fatal,
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::Reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::Pop::<i32>(packer);
        let expected = __Cr_function_8eaa9::<i32, i32>::__Cr_call_T_const_a7ced(&raw const (*this).expected_fn_, args);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl rt::Destroy for CWasmEntryArgTester<isize, f64> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester<isize, f64>) {
        CWasmEntryArgTester::<isize, f64>::local_dtor_7aa31(this)
    }
}

impl CWasmEntryArgTester<isize, f64> {
    #[inline]
    pub unsafe fn local_dtor_7aa31(this: *mut Self) {
        __Cr_function_8eaa9::<f64, isize>::__Cr_dtor_17641(&raw mut (*this).expected_fn_);
        wasm_WasmRunner_97b6d::<isize, f64>::dtor(&raw mut (*this).runner_);
    }

    #[inline]
    pub unsafe fn local_ctor_initializer_list_u8_function_fn_df2cd(
        this: *mut Self,
        wasm_function_bytes: initializer_list<u8>,
        expected_fn: *mut __Cr_function_8eaa9<f64, isize>,
    ) {
        wasm_WasmRunner_97b6d::<isize, f64>::wasm_ctor_TestExecutionTier_91_16780(
            &raw mut (*this).runner_,
            test_execution_tier::kTurbofan,
        );
        (*this).expected_fn_ = __Cr_function_8eaa9::<f64, isize>::__Cr_new_function_fn_ref_bd453(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_isize_f64(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle::<Code>::new();
        rt::local!(code, vector_JsType);
        vector_JsType::__Cr_ctor_T_25fe7(code, wasm_function_bytes);
        let _code = rt::guard(code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_JsType::data(code),
            vector_JsType::data(code).add(vector_JsType::size(code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }

    #[inline]
    pub unsafe fn CheckCall_f64(this: *mut Self, args: f64) {
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base)),
        );
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle::<Code>::internal_new_T_674_f08ef((*this).c_wasm_entry_),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), wasm_call_target);
        rt::check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base)),
            V8_Fatal,
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::Reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::Pop::<isize>(packer);
        let expected =
            __Cr_function_8eaa9::<f64, isize>::__Cr_call_T_const_a7ced(&raw const (*this).expected_fn_, args);
        let _cmp = CmpEQImpl_isize_isize(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl<ReturnType: Copy, Args0: Copy> CWasmEntryArgTester<ReturnType, Args0> {
    #[inline]
    pub unsafe fn WriteToBuffer(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: Args0) {
        CWasmArgumentsPacker::Push::<Args0>(packer, first);
    }
}

impl<Args0: Copy> CWasmEntryArgTester<f64, Args0> {
    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: Args0) {
        rt::local!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle::<Object>::new_T_669::<WasmInstanceObject>(
            TestingModuleBuilder::instance_object(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base)),
        );
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle::<Code>::internal_new_T_674_f08ef((*this).c_wasm_entry_),
            wasm_call_target,
            object_ref,
            CWasmArgumentsPacker::argv(packer),
        );
        WasmCodePointerTable::FreeEntry(GetProcessWideWasmCodePointerTable(), wasm_call_target);
        rt::check!(
            !Isolate::has_exception(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base)),
            V8_Fatal,
            c"!runner_.isolate()->has_exception()"
        );
        CWasmArgumentsPacker::Reset(packer);
        // Check the result.
        let result = CWasmArgumentsPacker::Pop::<f64>(packer);
        let expected =
            __Cr_function_8eaa9::<Args0, f64>::__Cr_call_T_const_a7ced(&raw const (*this).expected_fn_, args);
        let _cmp = CmpEQImpl_e87b(FloatCompareWrapper::<f64>::new(expected), FloatCompareWrapper::<f64>::new(result));
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

/// Pass int32_t, return int32_t.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_vtable {
    pub destroy: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test),
    pub delete: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test),
    pub SetUp: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test),
    pub TearDown: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test),
    pub TestBody: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test),
    pub Setup:
        unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_vtable {
        destroy: CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test::dtor,
        delete: |p0| unsafe {
            CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_VTABLE.0.0.slots as *const rt::Table;
        // Pass int32_t, return int32_t.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Return 2*<0> + 1.
        rt::local!(tester, CWasmEntryArgTester<i32, i32>);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<i32, i32>);
            CWasmEntryArgTester::<i32, i32>::local_ctor_initializer_list_u8_function_fn_f6f51(
                tester,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprI32Const as u8,
                        2 & (1u8 << 7).wrapping_sub(1),
                        kExprLocalGet as u8,
                        0,
                        kExprI32Mul as u8,
                        kExprI32Const as u8,
                        1 & (1u8 << 7).wrapping_sub(1),
                        kExprI32Add as u8,
                    ] as *const [u8; 8] as *const u8,
                    __size_: 8,
                },
                {
                    __Cr_function_8eaa9::<i32, i32>::__Cr_ctor_Lambda_void_Lambda_647_50558(
                        t_1.p(),
                        CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range_1 = ValueHelper::int32_vector();
        for v in rt::values(range_1.begin(), range_1.end()) {
            CWasmEntryArgTester::<i32, i32>::CheckCall_i32(tester, v);
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8739);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_int32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_8739::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test>>(
                    TestFactoryImpl::<CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test>::internal_new_d8808(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32) -> i32 { AddWithWraparound_i32(MulWithWraparound_i32(2, a), 1) }
}

/// Pass int64_t, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_vtable {
    pub destroy: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test),
    pub delete: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test),
    pub SetUp: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test),
    pub TearDown: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test),
    pub TestBody: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test),
    pub Setup: unsafe fn(
        *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_vtable {
        destroy: CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test::dtor,
        delete: |p0| unsafe {
            CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_VTABLE.0.0.slots as *const rt::Table;
        // Pass int64_t, return double.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Return (double)<0>.
        rt::local!(tester, CWasmEntryArgTester<f64, isize>);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<isize, f64>);
            CWasmEntryArgTester::<f64, isize>::local_ctor_initializer_list_u8_function_fn_e05b5(
                tester,
                initializer_list::<u8> {
                    __begin_: &[kExprLocalGet as u8, 0, kExprF64SConvertI64 as u8] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
                {
                    __Cr_function_8eaa9::<isize, f64>::__Cr_ctor_Lambda_void_Lambda_647_6d5a1(
                        t_1.p(),
                        CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range_1 = ValueHelper::int64_vector();
        for v in rt::values(range_1.begin(), range_1.end()) {
            CWasmEntryArgTester::<f64, isize>::CheckCall(tester, v);
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_006b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_double_int64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_006b::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test>,
                >(TestFactoryImpl::<
                    CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test,
                >::internal_new_558ad());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: isize) -> f64 { a as f64 }
}

/// Pass double, return int64_t.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_vtable {
    pub destroy: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test),
    pub delete: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test),
    pub SetUp: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test),
    pub TearDown: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test),
    pub TestBody: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test),
    pub Setup: unsafe fn(
        *mut CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_vtable {
        destroy: CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test::dtor,
        delete: |p0| unsafe {
            CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_VTABLE.0.0.slots as *const rt::Table;
        // Pass double, return int64_t.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Return (int64_t)<0>.
        rt::local!(tester, CWasmEntryArgTester<isize, f64>);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<f64, isize>);
            CWasmEntryArgTester::<isize, f64>::local_ctor_initializer_list_u8_function_fn_df2cd(
                tester,
                initializer_list::<u8> {
                    __begin_: &[kExprLocalGet as u8, 0, kExprI64SConvertF64 as u8] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
                {
                    __Cr_function_8eaa9::<f64, isize>::__Cr_ctor_Lambda_void_Lambda_647_4f24e(
                        t_1.p(),
                        CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range_1 = ValueHelper::float64_vector();
        for d in rt::values(range_1.begin(), range_1.end()) {
            if IsValueInRangeForNumericType_isize_f64(d) {
                CWasmEntryArgTester::<isize, f64>::CheckCall_f64(tester, d);
            }
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82c3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_int64_double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_82c3::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test>,
                >(TestFactoryImpl::<
                    CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test,
                >::internal_new_01e77());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, d: f64) -> isize { rt::f64_to_isize(d) }
}

/// Pass float, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_vtable {
    pub destroy: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test),
    pub delete: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test),
    pub SetUp: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test),
    pub TearDown: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test),
    pub TestBody: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test),
    pub Setup: unsafe fn(
        *mut CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_vtable {
        destroy: CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test::dtor,
        delete: |p0| unsafe {
            CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_VTABLE.0.0.slots as *const rt::Table;
        // Pass float, return double.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Return 2*(double)<0> + 1.
        rt::local!(tester, CWasmEntryArgTester<f64, f32>);
        {
            rt::temp!(t_1, __Cr_function_8eaa9<f32, f64>);
            CWasmEntryArgTester::<f64, f32>::local_ctor_initializer_list_u8_function_fn_a9499(
                tester,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprF64Const as u8,
                        base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 8) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 16) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 24) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 32) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 40) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 48) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&2.0) >> 56) as u8,
                        kExprLocalGet as u8,
                        0u8,
                        kExprF64ConvertF32 as u8,
                        kExprF64Mul as u8,
                        kExprF64Const as u8,
                        base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) >> 8) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) >> 16) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) >> 24) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) >> 32) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) >> 40) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) >> 48) as u8,
                        (base_bit_cast_T_144_2b5b3::<f64, usize>(&1.0) >> 56) as u8,
                        kExprF64Add as u8,
                    ] as *const [u8; 23] as *const u8,
                    __size_: 23,
                },
                {
                    __Cr_function_8eaa9::<f32, f64>::__Cr_ctor_Lambda_void_Lambda_647_17097(
                        t_1.p(),
                        CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range_1 = ValueHelper::float32_vector();
        for f in rt::values(range_1.begin(), range_1.end()) {
            CWasmEntryArgTester::<f64, f32>::CheckCall(tester, f);
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20eb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_float_double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_20eb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test>,
                >(TestFactoryImpl::<
                    CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test,
                >::internal_new_bd913());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, f: f32) -> f64 { 2.0 * f as f64 + 1.0 }
}

/// Pass two doubles, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_vtable {
    pub destroy: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test),
    pub delete: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test),
    pub SetUp: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test),
    pub TearDown: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test),
    pub TestBody: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test),
    pub Setup: unsafe fn(
        *mut CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_vtable {
        destroy: CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test::dtor,
        delete: |p0| unsafe {
            CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_VTABLE.0.0.slots as *const rt::Table;
        // Pass two doubles, return double.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Return <0> + <1>.
        rt::local!(tester, CWasmEntryArgTester_f64_f64_f64);
        {
            rt::temp!(t_1, __Cr_function_fn_1fac5);
            CWasmEntryArgTester_f64_f64_f64::ctor(
                tester,
                initializer_list::<u8> {
                    __begin_: &[kExprLocalGet as u8, 0, kExprLocalGet as u8, 1, kExprF64Add as u8] as *const [u8; 5]
                        as *const u8,
                    __size_: 5,
                },
                {
                    __Cr_function_fn_1fac5::__Cr_ctor_Lambda_void_Lambda_647_7d8d4(
                        t_1.p(),
                        CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let range_1 = ValueHelper::float64_vector();
        for d1 in rt::values(range_1.begin(), range_1.end()) {
            let range_2 = ValueHelper::float64_vector();
            for d2 in rt::values(range_2.begin(), range_2.end()) {
                CWasmEntryArgTester_f64_f64_f64::CheckCall(tester, d1, d2);
            }
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e021_9e021);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_double_double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                141,
            ),
            __Cr_unique_ptr_e021_9e021::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test>,
                >(TestFactoryImpl::<
                    CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test,
                >::internal_new_51704());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_double_double_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: f64, b: f64) -> f64 { a + b }
}

/// Pass int32_t, int64_t, float and double, return double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test {
    pub base: WasmExecutionTestBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_vtable {
    pub destroy: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test),
    pub delete: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test),
    pub SetUp: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test),
    pub TearDown: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test),
    pub TestBody: unsafe fn(*mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test),
    pub Setup: unsafe fn(
        *mut CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_VTABLE: rt::Const<(
    rt::VTable<CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_vtable {
        destroy: CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test::dtor,
        delete: |p0| unsafe {
            CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WasmExecutionTestBase::ctor(this as *mut WasmExecutionTestBase);
        *(this as *mut *const rt::Table) =
            &raw const CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_VTABLE.0.0.slots as *const rt::Table;
        // Pass int32_t, int64_t, float and double, return double.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // Convert all arguments to double, add them and return the sum.
        // <0+1+2> + <3>
        // <0+1> + <2>
        // <0> + <1>
        rt::local!(tester, CWasmEntryArgTester_f64_i32_isize_f32_f64);
        {
            rt::temp!(t_1, __Cr_function_efde5<i32>);
            CWasmEntryArgTester_f64_i32_isize_f32_f64::ctor(
                tester,
                initializer_list::<u8> {
                    __begin_: &[
                        kExprLocalGet as u8,
                        0,
                        /* <0> to double */ kExprF64SConvertI32 as u8,
                        kExprLocalGet as u8,
                        1,
                        kExprF64SConvertI64 as u8,
                        /* <1> to double */ kExprF64Add as u8,
                        kExprLocalGet as u8,
                        2,
                        kExprF64ConvertF32 as u8,
                        /* <2> to double */ kExprF64Add as u8,
                        kExprLocalGet as u8,
                        3,
                        /* <3> */ kExprF64Add as u8,
                    ] as *const [u8; 14] as *const u8,
                    __size_: 14,
                },
                {
                    <__Cr_function_efde5<i32>>::__Cr_ctor_Lambda_void_Lambda_647_5e0f3(
                        t_1.p(),
                        CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda { _empty: 0 },
                    );
                    t_1.live()
                },
            );
        }
        let _tester = rt::guard(tester);
        let test_values_i32 = ValueHelper::int32_vector();
        let test_values_i64 = ValueHelper::int64_vector();
        let test_values_f32 = ValueHelper::float32_vector();
        let test_values_f64 = ValueHelper::float64_vector();
        let max_len =
            test_values_i32.size().max(test_values_i64.size()).max(test_values_f32.size().max(test_values_f64.size()));
        for i in 0..max_len {
            let i32_ = *test_values_i32.op_index(rt::rem(i, test_values_i32.size()));
            let i64_ = *test_values_i64.op_index(rt::rem(i, test_values_i64.size()));
            let f32_ = *test_values_f32.op_index(rt::rem(i, test_values_f32.size()));
            let f64_ = *test_values_f64.op_index(rt::rem(i, test_values_f64.size()));
            CWasmEntryArgTester_f64_i32_isize_f32_f64::CheckCall(tester, i32_, i64_, f32_, f64_);
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c31);
        <basic_string<i8>>::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_AllTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver::<WasmExecutionTestBase>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                153,
            ),
            unique_ptr_5c31::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test>>(
                    TestFactoryImpl::<CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test>::internal_new_ee42c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmExecutionTestBase::dtor(this as *mut WasmExecutionTestBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl CWasmEntryTest_TestCWasmEntryArgPassing_AllTypes_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, a: i32, b: isize, c: f32, d: f64) -> f64 {
        0.0 + a as f64 + b as f64 + c as f64 + d
    }
}
