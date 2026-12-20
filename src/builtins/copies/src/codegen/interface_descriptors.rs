// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/codegen/interface-descriptors-inl.h, src/codegen/interface-descriptors.h

use crate::src::codegen::interface_descriptors::{
    CallDescriptors_Key, CallInterfaceDescriptor, StaticCallInterfaceDescriptor_FulfillPromiseDescriptor,
    StaticCallInterfaceDescriptor_RunMicrotasksDescriptor, StaticCallInterfaceDescriptor_WasmFXResumeThrowDescriptor,
    StaticCallInterfaceDescriptor_WasmFXResumeThrowRefDescriptor, StaticCallInterfaceDescriptor_WasmFXReturnDescriptor,
    StaticCallInterfaceDescriptor_WasmFXSuspendDescriptor, StaticCallInterfaceDescriptor_WasmFXSwitchDescriptor,
    WasmFXResumeThrowDescriptor, WasmFXResumeThrowRefDescriptor, WasmFXReturnDescriptor, WasmFXSwitchDescriptor,
};
use crate::src::codegen::x64::register_x64::Register;
use crate::src::copies::lib::array::{array_Register_1, array_Register_2, array_Register_4, array_Register_5};

impl StaticCallInterfaceDescriptor_RejectPromiseDescriptor {
    // static
    #[inline]
    pub unsafe fn registers() -> array_Register_5 { CallInterfaceDescriptor::DefaultRegisterArray() }
}

impl StaticCallInterfaceDescriptor_WasmThrowRefDescriptor {
    #[inline]
    pub unsafe fn registers() -> array_Register_5 { CallInterfaceDescriptor::DefaultRegisterArray() }
}

impl StaticCallInterfaceDescriptor_WasmFXSuspendDescriptor {
    // static
    #[inline]
    pub unsafe fn GetStackParameterCount() -> i32 {
        Self::GetParameterCount().wrapping_sub(Self::GetRegisterParameterCount())
    }
}

impl StaticCallInterfaceDescriptor_WasmFXSwitchDescriptor {
    #[inline]
    pub unsafe fn GetStackParameterCount() -> i32 {
        Self::GetParameterCount().wrapping_sub(Self::GetRegisterParameterCount())
    }
}

impl StaticCallInterfaceDescriptor_RejectPromiseDescriptor {
    // static
    #[inline]
    pub unsafe fn GetRegisterParameter(i: i32) -> Register {
        *array_Register_5::op_index(&mut Self::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor_RunMicrotasksDescriptor {
    #[inline]
    pub unsafe fn GetRegisterParameter(i: i32) -> Register {
        *array_Register_5::op_index(&mut Self::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor_WasmFXResumeThrowDescriptor {
    #[inline]
    pub unsafe fn GetRegisterParameter(i: i32) -> Register {
        *array_Register_4::op_index(&mut WasmFXResumeThrowDescriptor::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor_WasmFXResumeThrowRefDescriptor {
    #[inline]
    pub unsafe fn GetRegisterParameter(i: i32) -> Register {
        *array_Register_2::op_index(&mut WasmFXResumeThrowRefDescriptor::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor_WasmFXReturnDescriptor {
    #[inline]
    pub unsafe fn GetRegisterParameter(i: i32) -> Register {
        *array_Register_1::op_index(&mut WasmFXReturnDescriptor::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor_WasmFXSwitchDescriptor {
    #[inline]
    pub unsafe fn GetRegisterParameter(i: i32) -> Register {
        *array_Register_4::op_index(&mut WasmFXSwitchDescriptor::registers(), i as usize)
    }
}

impl StaticCallInterfaceDescriptor_WasmThrowRefDescriptor {
    #[inline]
    pub unsafe fn GetRegisterParameter(i: i32) -> Register {
        *array_Register_5::op_index(&mut Self::registers(), i as usize)
    }
}

// CRTP base class for call interface descriptors, which defines static getters
// for the various descriptor properties based on static values defined in the
// subclass.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_1f73 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_8826 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_ArrayIncludesSmiDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_7589 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_7bc6 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_5aaf {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_ArrayIndexOfSmiDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_8f4d {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_107e {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_AsyncGeneratorReturnDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_CloneFastJSArrayDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_2249 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_CreateDataPropertyDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_EnqueueMicrotaskDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_ExtractFastJSArrayDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_4e01 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_cb40 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_ForInFilterDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_405c {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_bfae {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_HasPropertyDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_IterableToFixedArrayDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_129f {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_8885 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_IterableToListDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_4711 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_MapIteratorToListDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_ObjectToStringDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_aed7 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_0af3 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_4305 {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_RegExpExecAtomDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_RejectPromiseDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_SetDataPropertiesDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_SetOrSetIteratorToListDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_SetPropertyDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_c46d {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_StringListFromIterableDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_StringToLowerCaseIntlDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_SubStringDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_WasmGetOwnPropertyDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_642b {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_233f {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_WasmThrowRefDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_WeakCollectionDeleteDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_WeakCollectionSetDescriptor {
    pub base: CallInterfaceDescriptor,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticCallInterfaceDescriptor_WeakMapLookupHashIndexDescriptor {
    pub base: CallInterfaceDescriptor,
}

impl StaticCallInterfaceDescriptor_FulfillPromiseDescriptor {
    #[inline]
    pub unsafe fn new(key: CallDescriptors_Key) -> Self { Self { base: CallInterfaceDescriptor::new(key) } }
}

impl StaticCallInterfaceDescriptor_RejectPromiseDescriptor {
    #[inline]
    pub unsafe fn new(key: CallDescriptors_Key) -> Self { Self { base: CallInterfaceDescriptor::new(key) } }
}
