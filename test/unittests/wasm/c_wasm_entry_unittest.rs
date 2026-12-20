// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/c-wasm-entry-unittest.cc

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::src::base::logging::{CmpEQImpl_i32_i32, V8_Fatal};
use crate::src::base::macros::bit_cast_usize_f64;
use crate::src::base::numerics::safe_conversions::IsValueInRangeForNumericType_isize_f64;
use crate::src::compiler::wasm_compiler::CompileCWasmEntry;
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::copies::base::overflowing_math::{AddWithWraparound_i32, MulWithWraparound_i32};
use crate::src::copies::lib::__functional::function::{__Cr_function_fn_1fac5, __Cr_function_fn_41395};
use crate::src::copies::lib::__vector::vector::vector_u8;
use crate::src::copies::lib::initializer_list::initializer_list_u8;
use crate::src::execution::execution::Execution;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle_Code, DirectHandle_Object, Handle_Code};
use crate::src::wasm::value_type::CanonicalSig;
use crate::src::wasm::wasm_arguments::CWasmArgumentsPacker;
use crate::src::wasm::wasm_code_manager::WasmCode;
use crate::src::wasm::wasm_code_pointer_table::{GetProcessWideWasmCodePointerTable, WasmCodePointerTable};
use crate::src::wasm::wasm_opcodes::{
    kExprF64Add, kExprF64Const, kExprF64ConvertF32, kExprF64Mul, kExprF64SConvertI32, kExprF64SConvertI64, kExprI32Add,
    kExprI32Const, kExprI32Mul, kExprI64SConvertF64, kExprLocalGet,
};
use crate::test_::common::value_helper::ValueHelper;
use crate::test_::common::wasm::wasm_run_utils::{TestingModuleBuilder, WasmRunnerBase, test_execution_tier};
use crate::test_::unittests::copies::lib::__functional::function::{
    __Cr_function_fn_75312, __Cr_function_fn_7f912, __Cr_function_fn_bc234, __Cr_function_fn_f2caa,
};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_e021_9e021, make_unique_064c, make_unique_0b48, make_unique_31d4, make_unique_5e26,
    make_unique_e175, make_unique_e8f4, unique_ptr_006b, unique_ptr_20eb, unique_ptr_5c31, unique_ptr_82c3,
    unique_ptr_8739,
};
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_e87b;
use crate::test_::unittests::copies::test_::common::value_helper::FloatCompareWrapper_f64;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_WasmExecutionTestBase, SuiteApiResolver_WasmExecutionTestBase,
};
use crate::test_::unittests::wasm::wasm_runner::{
    WasmExecutionTestBase, WasmRunner_f64_f32, WasmRunner_f64_f64_f64, WasmRunner_f64_i32_isize_f32_f64,
    WasmRunner_f64_isize, WasmRunner_i32_i32, WasmRunner_isize_f64,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, TestFactoryBase,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_f64_f64_f64 {
    pub runner_: WasmRunner_f64_f64_f64,
    pub expected_fn_: __Cr_function_fn_1fac5,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle_Code,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester_f64_f64_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester_f64_f64_f64) { CWasmEntryArgTester_f64_f64_f64::dtor(this) }
}

impl CWasmEntryArgTester_f64_f64_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_1fac5::dtor(&raw mut (*this).expected_fn_);
        WasmRunner_f64_f64_f64::dtor(&raw mut (*this).runner_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_f64_f32 {
    pub runner_: WasmRunner_f64_f32,
    pub expected_fn_: __Cr_function_fn_f2caa,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle_Code,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester_f64_f32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester_f64_f32) { CWasmEntryArgTester_f64_f32::dtor(this) }
}

impl CWasmEntryArgTester_f64_f32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_f2caa::dtor(&raw mut (*this).expected_fn_);
        WasmRunner_f64_f32::dtor(&raw mut (*this).runner_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_f64_i32_isize_f32_f64 {
    pub runner_: WasmRunner_f64_i32_isize_f32_f64,
    pub expected_fn_: __Cr_function_fn_7f912,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle_Code,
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
        __Cr_function_fn_7f912::dtor(&raw mut (*this).expected_fn_);
        WasmRunner_f64_i32_isize_f32_f64::dtor(&raw mut (*this).runner_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_f64_isize {
    pub runner_: WasmRunner_f64_isize,
    pub expected_fn_: __Cr_function_fn_bc234,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle_Code,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester_f64_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester_f64_isize) { CWasmEntryArgTester_f64_isize::dtor(this) }
}

impl CWasmEntryArgTester_f64_isize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_bc234::dtor(&raw mut (*this).expected_fn_);
        WasmRunner_f64_isize::dtor(&raw mut (*this).runner_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_i32_i32 {
    pub runner_: WasmRunner_i32_i32,
    pub expected_fn_: __Cr_function_fn_41395,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle_Code,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester_i32_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester_i32_i32) { CWasmEntryArgTester_i32_i32::dtor(this) }
}

impl CWasmEntryArgTester_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_41395::dtor(&raw mut (*this).expected_fn_);
        WasmRunner_i32_i32::dtor(&raw mut (*this).runner_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CWasmEntryArgTester_isize_f64 {
    pub runner_: WasmRunner_isize_f64,
    pub expected_fn_: __Cr_function_fn_75312,
    pub sig_: *const CanonicalSig,
    pub c_wasm_entry_: Handle_Code,
    pub wasm_code_: *mut WasmCode,
}

impl rt::Destroy for CWasmEntryArgTester_isize_f64 {
    #[inline(always)]
    unsafe fn destroy(this: *mut CWasmEntryArgTester_isize_f64) { CWasmEntryArgTester_isize_f64::dtor(this) }
}

impl CWasmEntryArgTester_isize_f64 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_fn_75312::dtor(&raw mut (*this).expected_fn_);
        WasmRunner_isize_f64::dtor(&raw mut (*this).runner_);
    }
}

impl CWasmEntryArgTester_f64_f64_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list_u8,
        expected_fn: *mut __Cr_function_fn_1fac5,
    ) {
        WasmRunner_f64_f64_f64::ctor(&raw mut (*this).runner_, test_execution_tier::kTurbofan);
        (*this).expected_fn_ = __Cr_function_fn_1fac5::new(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_f64_f64(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle_Code::new();
        let mut code = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(&raw mut code, wasm_function_bytes);
        let _code = rt::guard(&raw mut code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_u8::data(&raw mut code),
            vector_u8::data(&raw mut code).add(vector_u8::size(&raw const code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

impl CWasmEntryArgTester_f64_f32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list_u8,
        expected_fn: *mut __Cr_function_fn_f2caa,
    ) {
        WasmRunner_f64_f32::ctor(&raw mut (*this).runner_, test_execution_tier::kTurbofan);
        (*this).expected_fn_ = __Cr_function_fn_f2caa::new(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_f32(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle_Code::new();
        let mut code = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(&raw mut code, wasm_function_bytes);
        let _code = rt::guard(&raw mut code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_u8::data(&raw mut code),
            vector_u8::data(&raw mut code).add(vector_u8::size(&raw const code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

impl CWasmEntryArgTester_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list_u8,
        expected_fn: *mut __Cr_function_fn_7f912,
    ) {
        WasmRunner_f64_i32_isize_f32_f64::ctor(&raw mut (*this).runner_, test_execution_tier::kTurbofan);
        (*this).expected_fn_ = __Cr_function_fn_7f912::new(expected_fn);
        (*this).sig_ = WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_i32_isize_f32_f64(
            &raw mut (*this).runner_.base.base,
        ));
        (*this).c_wasm_entry_ = Handle_Code::new();
        let mut code = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(&raw mut code, wasm_function_bytes);
        let _code = rt::guard(&raw mut code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_u8::data(&raw mut code),
            vector_u8::data(&raw mut code).add(vector_u8::size(&raw const code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

impl CWasmEntryArgTester_f64_isize {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list_u8,
        expected_fn: *mut __Cr_function_fn_bc234,
    ) {
        WasmRunner_f64_isize::ctor(&raw mut (*this).runner_, test_execution_tier::kTurbofan);
        (*this).expected_fn_ = __Cr_function_fn_bc234::new(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_f64_isize(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle_Code::new();
        let mut code = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(&raw mut code, wasm_function_bytes);
        let _code = rt::guard(&raw mut code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_u8::data(&raw mut code),
            vector_u8::data(&raw mut code).add(vector_u8::size(&raw const code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

impl CWasmEntryArgTester_i32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list_u8,
        expected_fn: *mut __Cr_function_fn_41395,
    ) {
        WasmRunner_i32_i32::ctor(&raw mut (*this).runner_, test_execution_tier::kTurbofan);
        (*this).expected_fn_ = __Cr_function_fn_41395::new_function_fn_ref(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_i32_i32(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle_Code::new();
        let mut code = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(&raw mut code, wasm_function_bytes);
        let _code = rt::guard(&raw mut code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_u8::data(&raw mut code),
            vector_u8::data(&raw mut code).add(vector_u8::size(&raw const code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

impl CWasmEntryArgTester_isize_f64 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        wasm_function_bytes: initializer_list_u8,
        expected_fn: *mut __Cr_function_fn_75312,
    ) {
        WasmRunner_isize_f64::ctor(&raw mut (*this).runner_, test_execution_tier::kTurbofan);
        (*this).expected_fn_ = __Cr_function_fn_75312::new(expected_fn);
        (*this).sig_ =
            WasmRunnerBase::CanonicalizeSig(WasmRunnerBase::CreateSig_isize_f64(&raw mut (*this).runner_.base.base));
        (*this).c_wasm_entry_ = Handle_Code::new();
        let mut code = rt::room!(vector_u8);
        vector_u8::ctor_initializer_list_u8(&raw mut code, wasm_function_bytes);
        let _code = rt::guard(&raw mut code);
        WasmRunnerBase::Build_u8_ptr(
            &raw mut (*this).runner_.base.base,
            vector_u8::data(&raw mut code),
            vector_u8::data(&raw mut code).add(vector_u8::size(&raw const code)),
        );
        (*this).wasm_code_ =
            TestingModuleBuilder::GetFunctionCode(WasmRunnerBase::builder(&raw mut (*this).runner_.base.base), 0);
        (*this).c_wasm_entry_ =
            CompileCWasmEntry(WasmRunnerBase::isolate(&raw const (*this).runner_.base.base), (*this).sig_);
    }
}

impl CWasmEntryArgTester_f64_f64_f64 {
    #[inline]
    pub unsafe fn WriteToBuffer_f64_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f64, rest: f64) {
        CWasmArgumentsPacker::Push_f64(packer, first);
        Self::WriteToBuffer_f64(this, packer, rest);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f64) {
        CWasmArgumentsPacker::Push_f64(packer, first);
    }
}

impl CWasmEntryArgTester_f64_f32 {
    #[inline]
    pub unsafe fn WriteToBuffer_f32(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f32) {
        CWasmArgumentsPacker::Push_f32(packer, first);
    }
}

impl CWasmEntryArgTester_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn WriteToBuffer_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f64) {
        CWasmArgumentsPacker::Push_f64(packer, first);
    }

    #[inline]
    pub unsafe fn WriteToBuffer_f32_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f32, rest: f64) {
        CWasmArgumentsPacker::Push_f32(packer, first);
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
        CWasmArgumentsPacker::Push_i32(packer, first);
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
        CWasmArgumentsPacker::Push_isize(packer, first);
        Self::WriteToBuffer_f32_f64(this, packer, rest, rest_4);
    }
}

impl CWasmEntryArgTester_f64_isize {
    #[inline]
    pub unsafe fn WriteToBuffer_isize(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: isize) {
        CWasmArgumentsPacker::Push_isize(packer, first);
    }
}

impl CWasmEntryArgTester_i32_i32 {
    #[inline]
    pub unsafe fn WriteToBuffer_i32(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: i32) {
        CWasmArgumentsPacker::Push_i32(packer, first);
    }
}

impl CWasmEntryArgTester_isize_f64 {
    #[inline]
    pub unsafe fn WriteToBuffer_f64(this: *mut Self, packer: *mut CWasmArgumentsPacker, first: f64) {
        CWasmArgumentsPacker::Push_f64(packer, first);
    }
}

impl CWasmEntryArgTester_f64_f64_f64 {
    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: f64, args_2: f64) {
        rt::large!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_f64_f64(this, packer, args, args_2);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle_Object::new_WasmInstanceObject(TestingModuleBuilder::instance_object(
            WasmRunnerBase::builder(&raw mut (*this).runner_.base.base),
        ));
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle_Code::new_Code((*this).c_wasm_entry_),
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
        let result = CWasmArgumentsPacker::Pop_f64(packer);
        let expected = __Cr_function_fn_1fac5::call(&raw const (*this).expected_fn_, args, args_2);
        let _cmp = CmpEQImpl_e87b(FloatCompareWrapper_f64::new(expected), FloatCompareWrapper_f64::new(result));
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl CWasmEntryArgTester_f64_f32 {
    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: f32) {
        rt::large!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_f32(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle_Object::new_WasmInstanceObject(TestingModuleBuilder::instance_object(
            WasmRunnerBase::builder(&raw mut (*this).runner_.base.base),
        ));
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle_Code::new_Code((*this).c_wasm_entry_),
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
        let result = CWasmArgumentsPacker::Pop_f64(packer);
        let expected = __Cr_function_fn_f2caa::call(&raw const (*this).expected_fn_, args);
        let _cmp = CmpEQImpl_e87b(FloatCompareWrapper_f64::new(expected), FloatCompareWrapper_f64::new(result));
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl CWasmEntryArgTester_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: i32, args_2: isize, args_3: f32, args_4: f64) {
        rt::large!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_i32_isize_f32_f64(this, packer, args, args_2, args_3, args_4);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle_Object::new_WasmInstanceObject(TestingModuleBuilder::instance_object(
            WasmRunnerBase::builder(&raw mut (*this).runner_.base.base),
        ));
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle_Code::new_Code((*this).c_wasm_entry_),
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
        let result = CWasmArgumentsPacker::Pop_f64(packer);
        let expected = __Cr_function_fn_7f912::call(&raw const (*this).expected_fn_, args, args_2, args_3, args_4);
        let _cmp = CmpEQImpl_e87b(FloatCompareWrapper_f64::new(expected), FloatCompareWrapper_f64::new(result));
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl CWasmEntryArgTester_f64_isize {
    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: isize) {
        rt::large!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_isize(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle_Object::new_WasmInstanceObject(TestingModuleBuilder::instance_object(
            WasmRunnerBase::builder(&raw mut (*this).runner_.base.base),
        ));
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle_Code::new_Code((*this).c_wasm_entry_),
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
        let result = CWasmArgumentsPacker::Pop_f64(packer);
        let expected = __Cr_function_fn_bc234::call(&raw const (*this).expected_fn_, args);
        let _cmp = CmpEQImpl_e87b(FloatCompareWrapper_f64::new(expected), FloatCompareWrapper_f64::new(result));
        rt::check!(_cmp, V8_Fatal, c"DoubleWrapper(expected) == DoubleWrapper(result)");
    }
}

impl CWasmEntryArgTester_i32_i32 {
    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: i32) {
        rt::large!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_i32(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle_Object::new_WasmInstanceObject(TestingModuleBuilder::instance_object(
            WasmRunnerBase::builder(&raw mut (*this).runner_.base.base),
        ));
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle_Code::new_Code((*this).c_wasm_entry_),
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
        let result = CWasmArgumentsPacker::Pop_i32(packer);
        let expected = __Cr_function_fn_41395::call(&raw const (*this).expected_fn_, args);
        let _cmp = CmpEQImpl_i32_i32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CWasmEntryArgTester_isize_f64 {
    #[inline]
    pub unsafe fn CheckCall(this: *mut Self, args: f64) {
        rt::large!(packer, CWasmArgumentsPacker);
        CWasmArgumentsPacker::ctor(packer, CWasmArgumentsPacker::TotalSize((*this).sig_) as usize);
        let _packer = rt::guard(packer);
        Self::WriteToBuffer_f64(this, packer, args);
        let wasm_call_target = WasmCodePointerTable::AllocateAndInitializeEntry(
            GetProcessWideWasmCodePointerTable(),
            WasmCode::instruction_start((*this).wasm_code_),
            WasmCode::signature_hash((*this).wasm_code_),
        );
        let object_ref = DirectHandle_Object::new_WasmInstanceObject(TestingModuleBuilder::instance_object(
            WasmRunnerBase::builder(&raw mut (*this).runner_.base.base),
        ));
        Execution::CallWasm(
            WasmRunnerBase::isolate(&raw const (*this).runner_.base.base),
            DirectHandle_Code::new_Code((*this).c_wasm_entry_),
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
        let result = CWasmArgumentsPacker::Pop_isize(packer);
        let expected = __Cr_function_fn_75312::call(&raw const (*this).expected_fn_, args);
        let _cmp = CmpEQImpl_isize_isize(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(tester, CWasmEntryArgTester_i32_i32);
        {
            rt::large_temp!(t_1, __Cr_function_fn_41395);
            CWasmEntryArgTester_i32_i32::ctor(
                tester,
                initializer_list_u8 {
                    __begin_: &[
                        kExprI32Const as u8,
                        (2i32 & ((1 << 7) - 1)) as u8,
                        kExprLocalGet as u8,
                        0,
                        kExprI32Mul as u8,
                        kExprI32Const as u8,
                        (1i32 & ((1 << 7) - 1)) as u8,
                        kExprI32Add as u8,
                    ] as *const [u8; 8] as *const u8,
                    __size_: 8,
                },
                {
                    __Cr_function_fn_41395::ctor_Lambda_void(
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
            CWasmEntryArgTester_i32_i32::CheckCall(tester, v);
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_int32_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8739);
        string::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_int32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    93,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                93,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                93,
            ),
            unique_ptr_8739::release({
                *t_4.p() = make_unique_e8f4();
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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(tester, CWasmEntryArgTester_f64_isize);
        {
            rt::large_temp!(t_1, __Cr_function_fn_bc234);
            CWasmEntryArgTester_f64_isize::ctor(
                tester,
                initializer_list_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprF64SConvertI64 as u8] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
                {
                    __Cr_function_fn_bc234::ctor_Lambda_void(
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
            CWasmEntryArgTester_f64_isize::CheckCall(tester, v);
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_double_int64_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_006b);
        string::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_double_int64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    105,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                105,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                105,
            ),
            unique_ptr_006b::release({
                *t_4.p() = make_unique_5e26();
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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(tester, CWasmEntryArgTester_isize_f64);
        {
            rt::large_temp!(t_1, __Cr_function_fn_75312);
            CWasmEntryArgTester_isize_f64::ctor(
                tester,
                initializer_list_u8 {
                    __begin_: &[kExprLocalGet as u8, 0, kExprI64SConvertF64 as u8] as *const [u8; 3] as *const u8,
                    __size_: 3,
                },
                {
                    __Cr_function_fn_75312::ctor_Lambda_void(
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
                CWasmEntryArgTester_isize_f64::CheckCall(tester, d);
            }
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_int64_double_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82c3);
        string::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_int64_double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_82c3::release({
                *t_4.p() = make_unique_e175();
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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(tester, CWasmEntryArgTester_f64_f32);
        {
            rt::large_temp!(t_1, __Cr_function_fn_f2caa);
            CWasmEntryArgTester_f64_f32::ctor(
                tester,
                initializer_list_u8 {
                    __begin_: &[
                        kExprF64Const as u8,
                        bit_cast_usize_f64(&2.0) as u8,
                        (bit_cast_usize_f64(&2.0) >> 8) as u8,
                        (bit_cast_usize_f64(&2.0) >> 16) as u8,
                        (bit_cast_usize_f64(&2.0) >> 24) as u8,
                        (bit_cast_usize_f64(&2.0) >> 32) as u8,
                        (bit_cast_usize_f64(&2.0) >> 40) as u8,
                        (bit_cast_usize_f64(&2.0) >> 48) as u8,
                        (bit_cast_usize_f64(&2.0) >> 56) as u8,
                        kExprLocalGet as u8,
                        0u8,
                        kExprF64ConvertF32 as u8,
                        kExprF64Mul as u8,
                        kExprF64Const as u8,
                        bit_cast_usize_f64(&1.0) as u8,
                        (bit_cast_usize_f64(&1.0) >> 8) as u8,
                        (bit_cast_usize_f64(&1.0) >> 16) as u8,
                        (bit_cast_usize_f64(&1.0) >> 24) as u8,
                        (bit_cast_usize_f64(&1.0) >> 32) as u8,
                        (bit_cast_usize_f64(&1.0) >> 40) as u8,
                        (bit_cast_usize_f64(&1.0) >> 48) as u8,
                        (bit_cast_usize_f64(&1.0) >> 56) as u8,
                        kExprF64Add as u8,
                    ] as *const [u8; 23] as *const u8,
                    __size_: 23,
                },
                {
                    __Cr_function_fn_f2caa::ctor_Lambda_void(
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
            CWasmEntryArgTester_f64_f32::CheckCall(tester, f);
        }
    }
}

pub static CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_test_info_() {
    *CWasmEntryTest_TestCWasmEntryArgPassing_float_double_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_20eb);
        string::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_float_double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                129,
            ),
            unique_ptr_20eb::release({
                *t_4.p() = make_unique_064c();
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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(tester, CWasmEntryArgTester_f64_f64_f64);
        {
            rt::large_temp!(t_1, __Cr_function_fn_1fac5);
            CWasmEntryArgTester_f64_f64_f64::ctor(
                tester,
                initializer_list_u8 {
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e021_9e021);
        string::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_double_double".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                141,
            ),
            __Cr_unique_ptr_e021_9e021::release({
                *t_4.p() = make_unique_31d4();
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
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::large!(tester, CWasmEntryArgTester_f64_i32_isize_f32_f64);
        {
            rt::large_temp!(t_1, __Cr_function_fn_7f912);
            CWasmEntryArgTester_f64_i32_isize_f32_f64::ctor(
                tester,
                initializer_list_u8 {
                    __begin_: &[
                        kExprLocalGet as u8,
                        0,
                        kExprF64SConvertI32 as u8,
                        kExprLocalGet as u8,
                        1,
                        kExprF64SConvertI64 as u8,
                        kExprF64Add as u8,
                        kExprLocalGet as u8,
                        2,
                        kExprF64ConvertF32 as u8,
                        kExprF64Add as u8,
                        kExprLocalGet as u8,
                        3,
                        kExprF64Add as u8,
                    ] as *const [u8; 14] as *const u8,
                    __size_: 14,
                },
                {
                    __Cr_function_fn_7f912::ctor_Lambda_void(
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
        let max_len: usize =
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
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5c31);
        string::ctor_0(t_1.p(), c"CWasmEntryTest".as_ptr(), rt::zeroed!(allocator_i8));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"TestCWasmEntryArgPassing_AllTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator_i8),
                        );
                        t_3.live()
                    },
                    153,
                );
                t_2.live()
            },
            GetTypeId_WasmExecutionTestBase(),
            SuiteApiResolver_WasmExecutionTestBase::GetSetUpCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                153,
            ),
            SuiteApiResolver_WasmExecutionTestBase::GetTearDownCaseOrSuite(
                c"../../test/unittests/wasm/c-wasm-entry-unittest.cc".as_ptr(),
                153,
            ),
            unique_ptr_5c31::release({
                *t_4.p() = make_unique_0b48();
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
