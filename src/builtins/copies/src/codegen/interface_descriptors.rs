// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/interface-descriptors-inl.h

use crate::lib::array::__Cr_array_b7f31;
use crate::src::codegen::interface_descriptors::{
    StaticCallInterfaceDescriptor, WasmFXResumeThrowDescriptor, WasmFXResumeThrowRefDescriptor, WasmFXReturnDescriptor,
    WasmFXSuspendDescriptor, WasmFXSwitchDescriptor,
};
use crate::src::codegen::x64::register_x64::Register;

impl StaticCallInterfaceDescriptor<WasmFXSuspendDescriptor> {
    // static
    #[inline]
    pub unsafe fn internal_GetStackParameterCount_514c5() -> i32 {
        Self::internal_GetParameterCount_94203::<{ WasmFXSuspendDescriptor::kParameterCount }>()
            .wrapping_sub(Self::internal_GetRegisterParameterCount_1fda0())
    }
}

impl StaticCallInterfaceDescriptor<WasmFXSwitchDescriptor> {
    #[inline]
    pub unsafe fn internal_GetStackParameterCount_69ecd() -> i32 {
        Self::internal_GetParameterCount_94203::<{ WasmFXSwitchDescriptor::kParameterCount }>()
            .wrapping_sub(Self::internal_GetRegisterParameterCount_e841e())
    }

    // static
    #[inline]
    pub unsafe fn internal_GetRegisterParameter_i32_1a233(i: i32) -> Register {
        *__Cr_array_b7f31::<Register, 4>::op_index(&mut WasmFXSwitchDescriptor::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor<WasmFXResumeThrowDescriptor> {
    #[inline]
    pub unsafe fn internal_GetRegisterParameter_i32_38d06(i: i32) -> Register {
        *__Cr_array_b7f31::<Register, 4>::op_index(&mut WasmFXResumeThrowDescriptor::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor<WasmFXResumeThrowRefDescriptor> {
    #[inline]
    pub unsafe fn internal_GetRegisterParameter_i32_2056b(i: i32) -> Register {
        *__Cr_array_b7f31::<Register, 2>::op_index(&mut WasmFXResumeThrowRefDescriptor::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor<WasmFXReturnDescriptor> {
    #[inline]
    pub unsafe fn internal_GetRegisterParameter_i32_8b868(i: i32) -> Register {
        *__Cr_array_b7f31::<Register, 1>::op_index(&mut WasmFXReturnDescriptor::registers(), i as usize)
    }
}
