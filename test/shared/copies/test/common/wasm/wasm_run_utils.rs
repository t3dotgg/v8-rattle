// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__utility::empty::__empty;
use crate::lib::array::{__Cr_array_8103f, __Cr_array_92459, __Cr_array_b7f31};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::vector::base_Vector_02473;
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_4a3b5;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::wasm::value_type::ValueType;
use crate::test_::common::c_signature::MachineTypeForC_i32;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_i32_i32_i32, ManuallyImportedJSFunction, TestExecutionTier, WasmFunctionCompiler, WasmRunnerBase,
    wasm_CommonWasmRunner_43501,
};
use crate::test_::shared::copies::src::base::vector::VectorOf_array_DirectHandle_Object_0_ref;

impl WasmRunnerBase {
    /// Resets the state for building the next function.
    /// The main function called will always be the first function.
    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32(this), name)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }
}

impl CommonWasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_85029(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl wasm_CommonWasmRunner_43501<i32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d8f09(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_a3a11(this: *mut Self) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = __Cr_array_92459::<DirectHandle<Object>> {
            __elems_: [__empty { _empty: 0 }; 8],
            _of: std::marker::PhantomData,
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -559038737;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        // Otherwise it must be a number (Smi or HeapNumber).
        rt::check!(IsNumber(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsNumber(*result)");
        let value = Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            result.internal_op_deref_const_1a7e3(),
            SourceLocation::CurrentIfDebug(),
        ));
        // The JS API interprets all Wasm values as signed, hence we cast via the
        // signed equivalent type to avoid undefined behaviour in the casting.
        rt::f64_to_i32(value)
    }
}
