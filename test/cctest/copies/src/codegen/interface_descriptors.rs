// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/interface-descriptors-inl.h, src/codegen/interface-descriptors.h

use crate::src::codegen::interface_descriptors::{CallDescriptors_Key, CallInterfaceDescriptor, FirstInvalidRegister_5_0};
use crate::src::copies::lib::array::array_Register_5;
use crate::src::gen_::intl_wasm::interface_descriptors::FlattenIntoArrayWithMapFnDescriptor;

impl StaticCallInterfaceDescriptor_a8c4 {
    // static
    #[inline]
    pub unsafe fn registers() -> array_Register_5 { CallInterfaceDescriptor::DefaultRegisterArray() }

    // static
    #[inline]
    pub unsafe fn GetParameterCount() -> i32 { FlattenIntoArrayWithMapFnDescriptor::kParameterCount }

    // static
    #[inline]
    pub unsafe fn GetRegisterParameterCount() -> i32 {
        // The register parameter count is the minimum of:
        //   1. The number of named parameters in the descriptor, and
        //   2. The number of valid registers the descriptor provides with its
        //      registers() function, e.g. for {rax, rbx, no_reg} this number is 2.
        //   3. The maximum number of register parameters allowed (
        //      kMaxBuiltinRegisterParams for most builtins,
        //      kMaxTFSBuiltinRegisterParams for TFS builtins, customizable by the
        //      subclass otherwise).
        Self::GetParameterCount()
            .min(FirstInvalidRegister_5_0(Self::registers()) as i32)
            .min(FlattenIntoArrayWithMapFnDescriptor::kMaxRegisterParams)
    }

    // static
    #[inline]
    pub unsafe fn GetStackParameterCount() -> i32 {
        Self::GetParameterCount().wrapping_sub(Self::GetRegisterParameterCount())
    }
}

// CRTP base class for call interface descriptors, which defines static getters
// for the various descriptor properties based on static values defined in the
// subclass.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_a8c4 {
    pub base: CallInterfaceDescriptor,
}

impl StaticCallInterfaceDescriptor_a8c4 {
    #[inline]
    pub unsafe fn new(key: CallDescriptors_Key) -> Self { Self { base: CallInterfaceDescriptor::new(key) } }
}
