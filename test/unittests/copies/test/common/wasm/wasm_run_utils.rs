// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/common/wasm/wasm-run-utils.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::empty::__empty;
use crate::lib::array::{
    __Cr_array_8103f, __Cr_array_92459, __Cr_array_b7f31, array_DirectHandle_Object_1, array_DirectHandle_Object_2,
    array_DirectHandle_Object_3, array_DirectHandle_Object_4,
};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_256_59981, base_VectorOf_T_256_72a91, base_Vector_02473};
use crate::src::codegen::machine_type::MachineType;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::allocation_type;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::bigint::BigInt;
use crate::src::objects::casting::{
    internal_Cast_Tagged_Object_SourceLocation_520_19179, internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::IsBigInt;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::wasm::value_type::ValueType;
use crate::src::wasm::wasm_module::AddressType;
use crate::test_::common::c_signature::{
    MachineTypeForC_f32, MachineTypeForC_f64, MachineTypeForC_i16, MachineTypeForC_i32, MachineTypeForC_i8,
    MachineTypeForC_isize, MachineTypeForC_u16, MachineTypeForC_u32, MachineTypeForC_u8, MachineTypeForC_usize,
    MachineTypeForC_void,
};
use crate::test_::common::copies::src::base::logging::CmpEQImpl_f64_f64;
use crate::test_::common::wasm::wasm_run_utils::{
    CommonWasmRunner_f32_f32_f32, CommonWasmRunner_f32_f32_f32_f32_f32, CommonWasmRunner_f32_f32_f32_i32,
    CommonWasmRunner_f32_i32_i32, CommonWasmRunner_f64_f64_f64, CommonWasmRunner_f64_f64_f64_f64_f64,
    CommonWasmRunner_f64_f64_f64_i32, CommonWasmRunner_f64_i32_isize_f32_f64, CommonWasmRunner_i32_f32_f32,
    CommonWasmRunner_i32_f32_f32_f32, CommonWasmRunner_i32_f64_f64, CommonWasmRunner_i32_f64_f64_f64,
    CommonWasmRunner_i32_i16_i16, CommonWasmRunner_i32_i16_i32, CommonWasmRunner_i32_i32_i32,
    CommonWasmRunner_i32_i32_i32_i32, CommonWasmRunner_i32_i32_i32_i32_i32, CommonWasmRunner_i32_i32_i32_isize,
    CommonWasmRunner_i32_i32_isize, CommonWasmRunner_i32_i8_i16, CommonWasmRunner_i32_i8_i8,
    CommonWasmRunner_i32_i8_i8_i32, CommonWasmRunner_i32_isize_isize, CommonWasmRunner_i32_u16_u16,
    CommonWasmRunner_i32_u16_u32, CommonWasmRunner_i32_u32_u32, CommonWasmRunner_i32_u8_u16,
    CommonWasmRunner_i32_u8_u8, CommonWasmRunner_isize_i32_i32_i32, CommonWasmRunner_isize_isize_isize,
    CommonWasmRunner_isize_isize_isize_isize, CommonWasmRunner_isize_isize_isize_isize_isize,
    CommonWasmRunner_u32_u32_u32, CommonWasmRunner_u32_u32_u32_u32, CommonWasmRunner_u32_usize_usize,
    CommonWasmRunner_usize_usize_usize, IsSameNan, IsSameNan_f64, ManuallyImportedJSFunction, TestExecutionTier,
    TestingModuleBuilder, WasmFunctionCompiler, WasmRunnerBase, wasm_CommonWasmRunner_43501,
    wasm_CommonWasmRunner_ed68f,
};
use crate::test_::shared::copies::src::base::logging::{CmpEQImpl_f64_i32, CmpEQImpl_f64_u32};
use crate::test_::shared::copies::src::base::vector::VectorOf_array_DirectHandle_Object_0_ref;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_f64_f32;

impl TestingModuleBuilder {
    #[inline]
    pub unsafe fn AddMemoryElems_u8(this: *mut Self, count: u32, address_type: AddressType) -> *mut u8 {
        Self::AddMemory(
            this,
            count.wrapping_mul(size_of::<u8>() as u32),
            StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
            address_type,
            __Cr_optional_15d95::<usize>::__Cr_new_2e22f(),
        );
        Self::raw_mem_start_u8(this)
    }

    #[inline]
    pub unsafe fn raw_mem_start_u8(this: *const Self) -> *mut u8 { (*this).mem0_start_ }

    #[inline]
    pub unsafe fn raw_mem_end_u8(this: *const Self) -> *mut u8 {
        (*this).mem0_start_.offset((*this).mem0_size_ as isize)
    }

    #[inline]
    pub unsafe fn raw_mem_at_u8(this: *mut Self, i: i32) -> u8 {
        Self::ReadMemory::<u8>(this, (*this).mem0_start_.offset(i as isize))
    }

    #[inline]
    pub unsafe fn raw_val_at_i32(this: *mut Self, i: i32) -> i32 {
        Self::ReadMemory::<i32>(this, (*this).mem0_start_.offset(i as isize) as *mut i32)
    }
}

impl WasmRunnerBase {
    /// Resets the state for building the next function.
    /// The main function called will always be the first function.
    #[inline]
    pub unsafe fn NewFunction_f64_f64_f64_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64_f64_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f64_f64_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64_f64_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_i32_isize_f32_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_i32_isize_f32_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32_f32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32_f32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32_f32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32_f32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f64_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f64_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f64_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f64_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_i32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_i32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i16_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i16_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i16_i16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i16_i16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8_i16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8_i16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8_i8_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8_i8_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8_i8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8_i8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_i8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_i8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u8_u8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u8_u8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u8_u16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u8_u16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u16_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u16_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i32_u16_u16(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i32_u16_u16(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_i32_i32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_i32_i32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize_isize_isize_isize(
        this: *mut Self,
        name: *const i8,
    ) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize_isize_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_i8(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_i8(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_u32_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_u32_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_usize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_usize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_u32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_u32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_f64(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_f64(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_f32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_f32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_isize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_isize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_usize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_usize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_usize(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_usize(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_void_i32(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_void_i32(this), name)
    }

    #[inline]
    pub unsafe fn NewFunction_void(this: *mut Self, name: *const i8) -> *mut WasmFunctionCompiler {
        Self::NewFunction(this, Self::CreateSig_void(this), name)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64_f64_f64_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64_f64_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_i32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f64()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_i32_isize_f32_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_isize(), MachineTypeForC_f32(), MachineTypeForC_f64()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_usize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f64(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32_f32_f32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32_f32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_i32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_usize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_f32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f64_f64_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64(), MachineTypeForC_f64()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f64_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f64(), MachineTypeForC_f64()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f64()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f32_f32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32(), MachineTypeForC_f32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_f32(), MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_i32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_isize()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i32(), MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_isize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i16_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i16(), MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i16_i16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i16(), MachineTypeForC_i16()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i16()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8_i16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i8(), MachineTypeForC_i16()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8_i8_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i8(), MachineTypeForC_i8(), MachineTypeForC_i32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8_i8(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_i8(), MachineTypeForC_i8()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_i8(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i8()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u8_u8(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_u8(), MachineTypeForC_u8()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u8_u16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_u8(), MachineTypeForC_u16()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_u32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u16_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_u16(), MachineTypeForC_u32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i32_u16_u16(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_u16(), MachineTypeForC_u16()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_i32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f64()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_i32_i32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_i32(), MachineTypeForC_i32(), MachineTypeForC_i32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_97bc(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 32> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 32>::data(&raw mut param_machine_types),
            __Cr_array_b7f31::<MachineType, 32>::__Cr_size_const_4e757(&raw const param_machine_types),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_isize_isize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 4> {
            __elems_: [
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
                MachineTypeForC_isize(),
            ],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 4>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_isize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize(), MachineTypeForC_isize()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_isize(), MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_u32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_usize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_isize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_i8(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_i8(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f64()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_u32_u32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 3> {
            __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32(), MachineTypeForC_u32()],
        };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 3>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_u32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_u32(), MachineTypeForC_u32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_u32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_usize_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_usize(), MachineTypeForC_usize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_usize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_u32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_u32(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_f64(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f64()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_f32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_f32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_isize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_isize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_usize_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_b7f31::<MachineType, 2> { __elems_: [MachineTypeForC_usize(), MachineTypeForC_usize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_usize()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_usize(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_usize(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_void_i32(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types = __Cr_array_b7f31::<MachineType, 1> { __elems_: [MachineTypeForC_i32()] };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_b7f31::<MachineType, 1>::data(&raw mut param_machine_types),
            param_machine_types.__Cr_size_const_2ee19(),
        );
        Self::CreateSig(this, MachineTypeForC_void(), param_vec)
    }

    #[inline]
    pub unsafe fn CreateSig_void(this: *mut Self) -> *mut Signature<ValueType> {
        let mut param_machine_types =
            __Cr_array_8103f::<MachineType, 2> { __elems_: [__empty { _empty: 0 }; 2], _of: std::marker::PhantomData };
        let param_vec = base_Vector_02473::<MachineType>::new_T_usize(
            __Cr_array_8103f::<MachineType, 2>::data(&raw mut param_machine_types),
            param_machine_types.size(),
        );
        Self::CreateSig(this, MachineTypeForC_void(), param_vec)
    }
}

impl CommonWasmRunner_f64_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_3106b(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_f64_f64_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_f64(this: *mut Self, t: f64) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, t),
        )
    }

    #[inline]
    pub unsafe fn Call_f64(this: *mut Self, p: f64, p_2: f64, p_3: f64, p_4: f64) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_f64(this, p),
                Self::MakeParam_f64(this, p_2),
                Self::MakeParam_f64(this, p_3),
                Self::MakeParam_f64(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 4>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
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
        value
    }
}

impl CommonWasmRunner_f64_f64_f64_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_9195c(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_f64_f64_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_f64_f64_i32(this: *mut Self, p: f64, p_2: f64, p_3: i32) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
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
        value
    }
}

impl CommonWasmRunner_f64_f64_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_8d192(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f64_f64_b896b(this: *mut Self, p: f64, p_2: f64) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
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
        value
    }

    #[inline]
    pub unsafe fn CheckCallViaJS_f64(this: *mut Self, expected: f64, p: f64, p_3: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::wasm_Call_f64_f64_b896b(this, p, p_3);
        if isnan_f64(result) {
            rt::check!(
                IsSameNan_f64(expected, result),
                V8_Fatal,
                c"IsSameNan(static_cast<ReturnType>(expected), result)"
            );
            return;
        }
        let _cmp = CmpEQImpl_f64_f64(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl wasm_CommonWasmRunner_ed68f<f64, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_89dae(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f64_30398(this: *mut Self, p: f64) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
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
        value
    }
}

impl wasm_CommonWasmRunner_ed68f<f64, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1fdd8(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl CommonWasmRunner_f64_i32_isize_f32_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c00f5(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_i32_isize_f32_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl wasm_CommonWasmRunner_ed68f<f64, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b72c8(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_isize_ae6d2(this: *mut Self, p: isize) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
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
        value
    }
}

impl wasm_CommonWasmRunner_ed68f<f64, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_acf78(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_usize_62bbe(this: *mut Self, p: usize) -> f64 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045690984833335e19;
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
        value
    }
}

impl wasm_CommonWasmRunner_43501<f64> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_87c45(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_49d85(this: *mut Self) -> f64 {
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
            return 1.6045690984833335e19;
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
        value
    }
}

impl CommonWasmRunner_f32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e1bec(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32_f32_f32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_f32(this: *mut Self, t: f32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumber::<0>(factory as *mut FactoryBase<Factory>, t as f64),
        )
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self, p: f32, p_2: f32, p_3: f32, p_4: f32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_f32(this, p),
                Self::MakeParam_f32(this, p_2),
                Self::MakeParam_f32(this, p_3),
                Self::MakeParam_f32(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 4>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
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
        value as f32
    }
}

impl CommonWasmRunner_f32_f32_f32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_108b9(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32_f32_f32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_f32_f32_i32(this: *mut Self, p: f32, p_2: f32, p_3: i32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam(this, p), Self::MakeParam(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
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
        value as f32
    }
}

impl CommonWasmRunner_f32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b88e9(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f32_f32_5361e(this: *mut Self, p: f32, p_2: f32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f32(this, p), Self::MakeParam_f32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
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
        value as f32
    }

    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: f32, p_3: f32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::wasm_Call_f32_f32_5361e(this, p, p_3);
        if isnan(result) {
            rt::check!(
                IsSameNan(expected as f32, result),
                V8_Fatal,
                c"IsSameNan(static_cast<ReturnType>(expected), result)"
            );
            return;
        }
        let _cmp = CmpEQImpl_f64_f32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl wasm_CommonWasmRunner_ed68f<f32, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_07618(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f32_a8e9b(this: *mut Self, p: f32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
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
        value as f32
    }
}

impl CommonWasmRunner_f32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_985f6(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_i32_i32_19500(this: *mut Self, p: i32, p_2: i32) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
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
        value as f32
    }
}

impl wasm_CommonWasmRunner_ed68f<f32, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f9b16(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_isize_9a0f9(this: *mut Self, p: isize) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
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
        value as f32
    }
}

impl wasm_CommonWasmRunner_ed68f<f32, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_3344e(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_usize_7ecab(this: *mut Self, p: usize) -> f32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 1.6045691e19;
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
        value as f32
    }
}

impl wasm_CommonWasmRunner_43501<f32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_4a5ad(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_6b94f(this: *mut Self) -> f32 {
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
            return 1.6045691e19;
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
        value as f32
    }
}

impl CommonWasmRunner_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b0e77(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_f64_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_f64_f64_f64(this: *mut Self, p: f64, p_2: f64, p_3: f64) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2), Self::MakeParam_f64(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_f64_f64 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_62f06(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_f64_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f64_f64_84150(this: *mut Self, p: f64, p_2: f64) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f64(this, p), Self::MakeParam_f64(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<i32, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d1886(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f64_a7b7b(this: *mut Self, p: f64) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_a06c5(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_f32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_f32_f32_f32(this: *mut Self, p: f32, p_2: f32, p_3: f32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam(this, p), Self::MakeParam(this, p_2), Self::MakeParam(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_f32_f32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_48858(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_f32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f32_f32_8a1dd(this: *mut Self, p: f32, p_2: f32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_f32(this, p), Self::MakeParam_f32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<i32, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_aa1a7(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f32_e05ee(this: *mut Self, p: f32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_b3050(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i32_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_i32(this: *mut Self, t: i32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, t),
        )
    }

    #[inline]
    pub unsafe fn Call_i32(this: *mut Self, p: i32, p_2: i32, p_3: i32, p_4: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_i32(this, p),
                Self::MakeParam_i32(this, p_2),
                Self::MakeParam_i32(this, p_3),
                Self::MakeParam_i32(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 4>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f95f5(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_i32_i32_i32_112ec(this: *mut Self, p: i32, p_2: i32, p_3: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i32_i32_isize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_df6f6(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i32_i32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_i32_i32_isize(this: *mut Self, p: i32, p_2: i32, p_3: isize) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2), Self::MakeParam_isize(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i32_isize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_0a10a(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_i32_isize(this: *mut Self, p: i32, p_2: isize) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_isize(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<i32, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_71279(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_i32_70a3e(this: *mut Self, p: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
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

    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: i32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::wasm_Call_i32_70a3e(this, p);
        let _cmp = CmpEQImpl_f64_i32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_i32_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_3d106(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_isize_isize_97911(this: *mut Self, p: isize, p_2: isize) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_isize(this, p), Self::MakeParam_isize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<i32, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_07c23(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_isize_0e6ca(this: *mut Self, p: isize) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i16_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e2717(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i16_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_i16_i32(this: *mut Self, p: i16, p_2: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i16(this, p), Self::MakeParam_i32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i16_i16 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_d9cdf(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i16_i16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_i16_i16(this: *mut Self, p: i16, p_2: i16) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i16(this, p), Self::MakeParam_i16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<i32, i16> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1a2e5(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_i16(this: *mut Self, t: i16) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, t as i32),
        )
    }

    #[inline]
    pub unsafe fn Call_i16(this: *mut Self, p: i16) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i16(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i8_i16 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_9a79d(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i8_i16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_i8_i16(this: *mut Self, p: i8, p_2: i16) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam(this, p), Self::MakeParam_i16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i8_i8_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_baf98(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i8_i8_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_i8(this: *mut Self, t: i8) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, t as i32),
        )
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i8, p_2: i8, p_3: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i8(this, p), Self::MakeParam_i8(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_i8_i8 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_543b3(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i8_i8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i8, p_2: i8) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam(this, p), Self::MakeParam(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<i32, i8> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_21eb6(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_i8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_i8(this: *mut Self, t: i8) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromInt_0(factory as *mut FactoryBase<Factory>, t as i32),
        )
    }

    #[inline]
    pub unsafe fn Call(this: *mut Self, p: i8) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i8(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_u8_u8 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_5589b(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_u8_u8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_u8_u8(this: *mut Self, p: u8, p_2: u8) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u8(this, p), Self::MakeParam_u8(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_u8_u16 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_61d83(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_u8_u16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_u8_u16(this: *mut Self, p: u8, p_2: u16) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u8(this, p), Self::MakeParam_u16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_u32_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_538ee(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_u32_u32_9bd34(this: *mut Self, p: u32, p_2: u32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u32(this, p), Self::MakeParam_u32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<i32, u32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_94a84(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_u32_dbcb7(this: *mut Self, p: u32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_u32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_u16_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f76b8(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_u16_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_u16_u32(this: *mut Self, p: u16, p_2: u32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u16(this, p), Self::MakeParam_u32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl CommonWasmRunner_i32_u16_u16 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_cc2dc(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i32_u16_u16(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_u16_u16(this: *mut Self, p: u16, p_2: u16) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u16(this, p), Self::MakeParam_u16(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

impl wasm_CommonWasmRunner_ed68f<isize, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_a7e95(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f64_d7ffd(this: *mut Self, p: f64) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl wasm_CommonWasmRunner_ed68f<isize, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_373fb(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f32_8b987(this: *mut Self, p: f32) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_efe12(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_i32_i32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_i32_i32_i32_8924d(this: *mut Self, p: i32, p_2: i32, p_3: i32) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2), Self::MakeParam_i32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl wasm_CommonWasmRunner_ed68f<isize, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_ed4d1(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_i32_465ec(this: *mut Self, p: i32) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_82695(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 4, isolate);
        let main_fn =
            WasmRunnerBase::NewFunction_isize_isize_isize_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_isize(this: *mut Self, t: isize) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_84c5b::<BigInt>(BigInt::FromInt64_Isolate(
            WasmRunnerBase::isolate(this as *const WasmRunnerBase),
            t,
            allocation_type::kYoung,
        ))
    }

    #[inline]
    pub unsafe fn Call_isize(this: *mut Self, p: isize, p_2: isize, p_3: isize, p_4: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_4 {
            __elems_: [
                Self::MakeParam_isize(this, p),
                Self::MakeParam_isize(this, p_2),
                Self::MakeParam_isize(this, p_3),
                Self::MakeParam_isize(this, p_4),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 4>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_isize_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c57a4(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_isize_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn Call_isize(this: *mut Self, p: isize, p_2: isize, p_3: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [
                Self::MakeParam_isize(this, p),
                Self::MakeParam_isize(this, p_2),
                Self::MakeParam_isize(this, p_3),
            ],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl CommonWasmRunner_isize_isize_isize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_8c70e(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_isize_isize_1c39d(this: *mut Self, p: isize, p_2: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_isize(this, p), Self::MakeParam_isize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl wasm_CommonWasmRunner_ed68f<isize, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_4b4fe(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_isize_553a5(this: *mut Self, p: isize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl wasm_CommonWasmRunner_ed68f<isize, u32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_67c8d(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_u32_a2032(this: *mut Self, p: u32) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_u32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl wasm_CommonWasmRunner_ed68f<isize, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_be4bf(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_usize_11661(this: *mut Self, p: usize) -> isize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl wasm_CommonWasmRunner_43501<isize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1cfb2(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_d60e7(this: *mut Self) -> isize {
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
            return -2401053088876216593;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        )
    }
}

impl wasm_CommonWasmRunner_43501<i8> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_dffe8(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_i8(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_09b50(this: *mut Self) -> i8 {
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
            return -17;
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
        rt::f64_to_i8(value)
    }
}

impl wasm_CommonWasmRunner_ed68f<u32, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_40af0(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f64_db5ab(this: *mut Self, p: f64) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }
}

impl wasm_CommonWasmRunner_ed68f<u32, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_62287(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f32_3d763(this: *mut Self, p: f32) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }
}

impl wasm_CommonWasmRunner_ed68f<u32, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c63e2(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_i32_83328(this: *mut Self, p: i32) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }
}

impl CommonWasmRunner_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_2c9b0(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 3, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_u32_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn MakeParam_u32(this: *mut Self, t: u32) -> DirectHandle<Object> {
        let factory = Isolate::factory(WasmRunnerBase::isolate(this as *const WasmRunnerBase));
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromUint::<0>(factory as *mut FactoryBase<Factory>, t),
        )
    }

    #[inline]
    pub unsafe fn Call_u32(this: *mut Self, p: u32, p_2: u32, p_3: u32) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_3 {
            __elems_: [Self::MakeParam_u32(this, p), Self::MakeParam_u32(this, p_2), Self::MakeParam_u32(this, p_3)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_59981::<DirectHandle<Object>, 3>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }

    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64, p: u32, p_3: u32, p_4: u32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::Call_u32(this, p, p_3, p_4);
        let _cmp = CmpEQImpl_f64_u32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_u32_u32_u32 {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_be5f4(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_u32_u32_9e937(this: *mut Self, p: u32, p_2: u32) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_u32(this, p), Self::MakeParam_u32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }
}

impl wasm_CommonWasmRunner_ed68f<u32, u32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_e788e(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_u32_0db4a(this: *mut Self, p: u32) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_u32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }

    #[inline]
    pub unsafe fn CheckCallViaJS_u32(this: *mut Self, expected: f64, p: u32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::wasm_Call_u32_0db4a(this, p);
        let _cmp = CmpEQImpl_f64_u32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}

impl CommonWasmRunner_u32_usize_usize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_1c486(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_usize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_usize_usize_491e8(this: *mut Self, p: usize, p_2: usize) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_usize(this, p), Self::MakeParam_usize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }
}

impl wasm_CommonWasmRunner_ed68f<u32, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_f299c(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_usize_4ac64(this: *mut Self, p: usize) -> u32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }
}

impl wasm_CommonWasmRunner_43501<u32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_16384(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_u32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_d6b87(this: *mut Self) -> u32 {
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
            return 3735928559;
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
        rt::f64_to_i32(value) as u32
    }

    #[inline]
    pub unsafe fn CheckCallViaJS(this: *mut Self, expected: f64) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::wasm_Call_d6b87(this);
        let _cmp = CmpEQImpl_f64_u32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }

    #[inline]
    pub unsafe fn CheckCallViaJSTraps(this: *mut Self) {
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
        rt::check!(retval.is_null(), V8_Fatal, c"retval.is_null()");
    }

    #[inline]
    pub unsafe fn SetMaxSteps(this: *mut Self, n: i32) {
        TestingModuleBuilder::set_max_steps(&raw mut (*this).base.builder_, n);
    }
}

impl wasm_CommonWasmRunner_ed68f<usize, f64> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c65d9(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_usize_f64(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f64_aec31(this: *mut Self, p: f64) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_f64(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl wasm_CommonWasmRunner_ed68f<usize, f32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_321a0(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_usize_f32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_f32_1e5bb(this: *mut Self, p: f32) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl wasm_CommonWasmRunner_ed68f<usize, i32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c7886(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_usize_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_i32_cc7e2(this: *mut Self, p: i32) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_i32(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl wasm_CommonWasmRunner_ed68f<usize, isize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_7574d(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_usize_isize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_isize_773f5(this: *mut Self, p: isize) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_isize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl CommonWasmRunner_usize_usize_usize {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_c5b0e(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 2, isolate);
        let main_fn = WasmRunnerBase::NewFunction_usize_usize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_usize_usize_02fe9(this: *mut Self, p: usize, p_2: usize) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_2 {
            __elems_: [Self::MakeParam_usize(this, p), Self::MakeParam_usize(this, p_2)],
        };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl wasm_CommonWasmRunner_ed68f<usize, usize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_168d0(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_usize_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_usize_32561(this: *mut Self, p: usize) -> usize {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = array_DirectHandle_Object_1 { __elems_: [Self::MakeParam_usize(this, p)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<1>(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
        if retval.is_null() {
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl wasm_CommonWasmRunner_43501<usize> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_395b3(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_usize(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_49c6f(this: *mut Self) -> usize {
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
            return 0xDEADBEEFDEADBEEF;
        }
        let result = retval.ToHandleChecked();
        // For int64_t and uint64_t returns we will get a BigInt.
        rt::check!(IsBigInt(result.internal_op_deref_const_1a7e3()), V8_Fatal, c"IsBigInt(*result)");
        BigInt::AsInt64(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<BigInt>(
                result.internal_op_deref_const_1a7e3(),
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            std::ptr::null_mut::<bool>(),
        ) as usize
    }
}

impl wasm_CommonWasmRunner_ed68f<(), i32> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_7952a(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 1, isolate);
        let main_fn = WasmRunnerBase::NewFunction_void_i32(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }
}

impl wasm_CommonWasmRunner_43501<()> {
    #[inline]
    pub unsafe fn wasm_ctor_Isolate_ptr_TestExecutionTier_ManuallyImportedJ_deb04(
        this: *mut Self,
        isolate: *mut Isolate,
        execution_tier: TestExecutionTier,
        maybe_import: *mut ManuallyImportedJSFunction,
        main_fn_name: *const i8,
    ) {
        WasmRunnerBase::ctor(this as *mut WasmRunnerBase, maybe_import, execution_tier, 0, isolate);
        let main_fn = WasmRunnerBase::NewFunction_void(this as *mut WasmRunnerBase, main_fn_name);
        // Non-zero if there is an import.
        (*this).base.main_fn_index_ = WasmFunctionCompiler::function_index(main_fn) as i32;
    }

    #[inline]
    pub unsafe fn wasm_Call_58572(this: *mut Self) {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs = __Cr_array_92459::<DirectHandle<Object>> {
            __elems_: [__empty { _empty: 0 }; 8],
            _of: std::marker::PhantomData,
        };
        WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            VectorOf_array_DirectHandle_Object_0_ref(&raw mut param_objs)
                .to_Vector_const_DirectHandle_Object_DirectHandle_Object(),
        );
    }
}

impl CommonWasmRunner_i32_i32_i32 {
    #[inline]
    pub unsafe fn wasm_Call_i32_i32_e3fde(this: *mut Self, p: i32, p_2: i32) -> i32 {
        // We should only call code after having built it (via one of the
        // `Build(...)` methods).
        rt::check!((*this).base.compiled_, V8_Fatal, c"compiled_");
        let mut param_objs =
            array_DirectHandle_Object_2 { __elems_: [Self::MakeParam_i32(this, p), Self::MakeParam_i32(this, p_2)] };
        let retval = WasmRunnerBase::CallViaJS(
            this as *mut WasmRunnerBase,
            (*WasmRunnerBase::function(this as *mut WasmRunnerBase)).func_index,
            base_VectorOf_T_256_72a91::<2>(&raw mut param_objs)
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

    #[inline]
    pub unsafe fn CheckCallViaJS_i32(this: *mut Self, expected: f64, p: i32, p_3: i32) {
        // TODO(clemensb): Inline into callers; use {Call} and {CHECK_EQ} directly.
        let result = Self::wasm_Call_i32_i32_e3fde(this, p, p_3);
        let _cmp = CmpEQImpl_f64_i32(expected, result);
        rt::check!(_cmp, V8_Fatal, c"expected == result");
    }
}
