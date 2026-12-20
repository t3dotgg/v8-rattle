// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__utility::empty::__empty;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::Vector_MachineType;
use crate::src::codegen::signature::FunctionSig;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle_Object;
use crate::src::objects::casting::Cast_Number_Object_Tagged;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::test_::common::c_signature::MachineTypeForC_i32;
use crate::test_::common::wasm::wasm_run_utils::{
    ManuallyImportedJSFunction, TestExecutionTier, WasmFunctionCompiler, WasmRunnerBase,
};
use crate::test_::shared::copies::lib::array::{array_DirectHandle_Object_0, array_MachineType_0, array_MachineType_2};
use crate::test_::shared::copies::src::base::vector::VectorOf_array_DirectHandle_Object_0_ref;

impl WasmRunnerBase {
    // Resets the state for building the next function.
    // The main function called will always be the first function.
    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32(this), name)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_2 { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32()] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_2::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32(this: *mut Self) -> *mut FunctionSig {
        let mut param_machine_types = array_MachineType_0 { __elems_: [__empty { _empty: 0 }; 2] };
        let param_vec = Vector_MachineType::new(
            array_MachineType_0::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32_i32_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CommonWasmRunner_i32 {
    pub base: WasmRunnerBase,
}

impl CommonWasmRunner_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { WasmRunnerBase::dtor(this as *mut WasmRunnerBase); }
}

impl CommonWasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_i32 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn: *mut WasmFunctionCompiler =
            WasmRunnerBase::NewFunction_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i32 {
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_0 { __elems_: [__empty { _empty: 0 }; 8] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result: DirectHandle_Object = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsNumber(result.op_deref()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            result.op_deref(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}
