// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_internal::{Internals, Internals_StaticReadOnlyRoot, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Array, Local_ArrayBuffer, Local_ArrayBufferBase, Local_BigInt, Local_Boolean, Local_Data, Local_External,
    Local_Function, Local_Integer, Local_Number, Local_Object, Local_Primitive, Local_Promise, Local_String_,
    Local_Value,
};
use crate::include::v8_persistent_handle::Global_Value;
use crate::include::v8_primitive::{Integer, Number, Undefined};
use crate::lib::__optional::optional::optional_usize;
use crate::src::api::api::{GetFunctionTemplateDataV2, ShouldThrowOnError};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValue_Array {
    pub value_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValue_Boolean {
    pub value_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValue_Integer {
    pub value_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValue_Value {
    pub value_: *mut usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValue_void {
    pub value_: *mut usize,
}

impl ReturnValue_Array {
    // See FunctionCallbackInfo.
    pub const kIsolateValueIndex: i32 = -1;
}

impl ReturnValue_Boolean {
    pub const kIsolateValueIndex: i32 = -1;
}

impl ReturnValue_Integer {
    pub const kIsolateValueIndex: i32 = -1;
}

impl ReturnValue_Value {
    pub const kIsolateValueIndex: i32 = -1;
}

impl ReturnValue_void {
    pub const kIsolateValueIndex: i32 = -1;
}

// *
// The argument information given to function call callbacks.  This
// class provides access to information about the context of the call,
// including the receiver, the number and values of arguments, and
// the holder of the function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackInfo_Value {
    // Declare as mutable to let GC modify the contents of the slots even though
    // it's not possible to change values via this class.
    // Define the array size as 1 to make it clear that we are going to access
    // it out-of-bounds from both sides anyway.
    pub values_: [usize; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackInfo_void {
    // Declare as mutable to let GC modify the contents of the slots even though
    // it's not possible to change values via this class.
    // Define the array size as 1 to make it clear that we are going to access
    // it out-of-bounds from both sides anyway.
    pub values_: [usize; 1],
}

// Frame block, matches the layout of ApiCallbackExitFrame.
// See ApiCallbackExitFrameConstants.
pub type FunctionCallbackInfo_Value_Enum = i32;
impl FunctionCallbackInfo_Value {
    pub const kNewTargetIndex: FunctionCallbackInfo_Value_Enum = -1;
    pub const kArgcIndex: FunctionCallbackInfo_Value_Enum = 0;
    pub const kFrameSPIndex: FunctionCallbackInfo_Value_Enum = 1;
    pub const kFrameTypeIndex: FunctionCallbackInfo_Value_Enum = 2;
    pub const kFrameConstantPoolIndex: FunctionCallbackInfo_Value_Enum = 3;
    pub const kFrameFPIndex: FunctionCallbackInfo_Value_Enum =
        FunctionCallbackInfo_Value::kFrameConstantPoolIndex + Internals::kFrameCPSlotCount;
    pub const kFramePCIndex: FunctionCallbackInfo_Value_Enum = 4;
    pub const kFirstApiArgumentIndex: FunctionCallbackInfo_Value_Enum = 5;
    pub const kIsolateIndex: FunctionCallbackInfo_Value_Enum = FunctionCallbackInfo_Value::kFirstApiArgumentIndex;
    pub const kReturnValueIndex: FunctionCallbackInfo_Value_Enum = 6;
    pub const kContextIndex: FunctionCallbackInfo_Value_Enum = 7;
    pub const kTargetIndex: FunctionCallbackInfo_Value_Enum = 8;
    pub const kReceiverIndex: FunctionCallbackInfo_Value_Enum = 9;
    pub const kFirstJSArgumentIndex: FunctionCallbackInfo_Value_Enum = 10;
    pub const kArgsLength: FunctionCallbackInfo_Value_Enum = FunctionCallbackInfo_Value::kReceiverIndex + 1;
    pub const kOptionalArgsLength: FunctionCallbackInfo_Value_Enum = 1;
    pub const kApiArgsLength: FunctionCallbackInfo_Value_Enum =
        FunctionCallbackInfo_Value::kReceiverIndex - FunctionCallbackInfo_Value::kFirstApiArgumentIndex;
}

pub type FunctionCallbackInfo_void_Enum = i32;
impl FunctionCallbackInfo_void {
    pub const kNewTargetIndex: FunctionCallbackInfo_void_Enum = -1;
    pub const kArgcIndex: FunctionCallbackInfo_void_Enum = 0;
    pub const kFrameSPIndex: FunctionCallbackInfo_void_Enum = 1;
    pub const kFrameTypeIndex: FunctionCallbackInfo_void_Enum = 2;
    pub const kFrameConstantPoolIndex: FunctionCallbackInfo_void_Enum = 3;
    pub const kFrameFPIndex: FunctionCallbackInfo_void_Enum =
        FunctionCallbackInfo_void::kFrameConstantPoolIndex + Internals::kFrameCPSlotCount;
    pub const kFramePCIndex: FunctionCallbackInfo_void_Enum = 4;
    pub const kFirstApiArgumentIndex: FunctionCallbackInfo_void_Enum = 5;
    pub const kIsolateIndex: FunctionCallbackInfo_void_Enum = FunctionCallbackInfo_void::kFirstApiArgumentIndex;
    pub const kReturnValueIndex: FunctionCallbackInfo_void_Enum = 6;
    pub const kContextIndex: FunctionCallbackInfo_void_Enum = 7;
    pub const kTargetIndex: FunctionCallbackInfo_void_Enum = 8;
    pub const kReceiverIndex: FunctionCallbackInfo_void_Enum = 9;
    pub const kFirstJSArgumentIndex: FunctionCallbackInfo_void_Enum = 10;
    pub const kArgsLength: FunctionCallbackInfo_void_Enum = FunctionCallbackInfo_void::kReceiverIndex + 1;
    pub const kOptionalArgsLength: FunctionCallbackInfo_void_Enum = 1;
    pub const kApiArgsLength: FunctionCallbackInfo_void_Enum =
        FunctionCallbackInfo_void::kReceiverIndex - FunctionCallbackInfo_void::kFirstApiArgumentIndex;
}

impl FunctionCallbackInfo_Value {
    #[inline]
    pub unsafe fn address_of_first_argument(this: *const Self) -> *mut usize {
        (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kFirstJSArgumentIndex as isize)
    }
}

// *
// The information passed to a property callback about the context
// of the property access.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackInfo_Array {
    // Declare as mutable to let GC modify the contents of the slots even though
    // it's not possible to change values via this class.
    // Define the array size as 1 to make it clear that we are going to access
    // it out-of-bounds anyway.
    pub args_: [usize; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackInfo_Boolean {
    // Declare as mutable to let GC modify the contents of the slots even though
    // it's not possible to change values via this class.
    // Define the array size as 1 to make it clear that we are going to access
    // it out-of-bounds anyway.
    pub args_: [usize; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackInfo_Integer {
    // Declare as mutable to let GC modify the contents of the slots even though
    // it's not possible to change values via this class.
    // Define the array size as 1 to make it clear that we are going to access
    // it out-of-bounds anyway.
    pub args_: [usize; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackInfo_Value {
    // Declare as mutable to let GC modify the contents of the slots even though
    // it's not possible to change values via this class.
    // Define the array size as 1 to make it clear that we are going to access
    // it out-of-bounds anyway.
    pub args_: [usize; 1],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackInfo_void {
    // Declare as mutable to let GC modify the contents of the slots even though
    // it's not possible to change values via this class.
    // Define the array size as 1 to make it clear that we are going to access
    // it out-of-bounds anyway.
    pub args_: [usize; 1],
}

// Frame block, matches the layout of ApiAccessorExitFrame.
// See ApiAccessorExitFrameConstants.
pub type PropertyCallbackInfo_Array_Enum = u32;
impl PropertyCallbackInfo_Array {
    pub const kPropertyKeyIndex: PropertyCallbackInfo_Array_Enum = 0;
    pub const kFrameSPIndex: PropertyCallbackInfo_Array_Enum = 1;
    pub const kFrameTypeIndex: PropertyCallbackInfo_Array_Enum = 2;
    pub const kFrameConstantPoolIndex: PropertyCallbackInfo_Array_Enum = 3;
    pub const kFrameFPIndex: PropertyCallbackInfo_Array_Enum =
        (PropertyCallbackInfo_Array::kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const kFramePCIndex: PropertyCallbackInfo_Array_Enum = 4;
    pub const kFirstApiArgumentIndex: PropertyCallbackInfo_Array_Enum = 5;
    pub const kIsolateIndex: PropertyCallbackInfo_Array_Enum = PropertyCallbackInfo_Array::kFirstApiArgumentIndex;
    pub const kReturnValueIndex: PropertyCallbackInfo_Array_Enum = 6;
    pub const kCallbackInfoIndex: PropertyCallbackInfo_Array_Enum = 7;
    pub const kHolderIndex: PropertyCallbackInfo_Array_Enum = 8;
    pub const kFirstOptionalArgument: PropertyCallbackInfo_Array_Enum = 9;
    pub const kShouldThrowOnErrorIndex: PropertyCallbackInfo_Array_Enum =
        PropertyCallbackInfo_Array::kFirstOptionalArgument;
    pub const kValueIndex: PropertyCallbackInfo_Array_Enum = 10;
    pub const kFullArgsLength: PropertyCallbackInfo_Array_Enum = 11;
    pub const kMandatoryArgsLength: PropertyCallbackInfo_Array_Enum =
        PropertyCallbackInfo_Array::kFirstOptionalArgument;
    pub const kOptionalArgsLength: PropertyCallbackInfo_Array_Enum = (PropertyCallbackInfo_Array::kFullArgsLength
        as i32
        - PropertyCallbackInfo_Array::kFirstOptionalArgument as i32)
        as u32;
    pub const kMandatoryApiArgsLength: PropertyCallbackInfo_Array_Enum =
        (PropertyCallbackInfo_Array::kMandatoryArgsLength as i32
            - PropertyCallbackInfo_Array::kFirstApiArgumentIndex as i32) as u32;
    pub const kFullApiArgsLength: PropertyCallbackInfo_Array_Enum = (PropertyCallbackInfo_Array::kFullArgsLength as i32
        - PropertyCallbackInfo_Array::kFirstApiArgumentIndex as i32)
        as u32;
}

pub type PropertyCallbackInfo_Boolean_Enum = u32;
impl PropertyCallbackInfo_Boolean {
    pub const kPropertyKeyIndex: PropertyCallbackInfo_Boolean_Enum = 0;
    pub const kFrameSPIndex: PropertyCallbackInfo_Boolean_Enum = 1;
    pub const kFrameTypeIndex: PropertyCallbackInfo_Boolean_Enum = 2;
    pub const kFrameConstantPoolIndex: PropertyCallbackInfo_Boolean_Enum = 3;
    pub const kFrameFPIndex: PropertyCallbackInfo_Boolean_Enum =
        (PropertyCallbackInfo_Boolean::kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const kFramePCIndex: PropertyCallbackInfo_Boolean_Enum = 4;
    pub const kFirstApiArgumentIndex: PropertyCallbackInfo_Boolean_Enum = 5;
    pub const kIsolateIndex: PropertyCallbackInfo_Boolean_Enum = PropertyCallbackInfo_Boolean::kFirstApiArgumentIndex;
    pub const kReturnValueIndex: PropertyCallbackInfo_Boolean_Enum = 6;
    pub const kCallbackInfoIndex: PropertyCallbackInfo_Boolean_Enum = 7;
    pub const kHolderIndex: PropertyCallbackInfo_Boolean_Enum = 8;
    pub const kFirstOptionalArgument: PropertyCallbackInfo_Boolean_Enum = 9;
    pub const kShouldThrowOnErrorIndex: PropertyCallbackInfo_Boolean_Enum =
        PropertyCallbackInfo_Boolean::kFirstOptionalArgument;
    pub const kValueIndex: PropertyCallbackInfo_Boolean_Enum = 10;
    pub const kFullArgsLength: PropertyCallbackInfo_Boolean_Enum = 11;
    pub const kMandatoryArgsLength: PropertyCallbackInfo_Boolean_Enum =
        PropertyCallbackInfo_Boolean::kFirstOptionalArgument;
    pub const kOptionalArgsLength: PropertyCallbackInfo_Boolean_Enum =
        (PropertyCallbackInfo_Boolean::kFullArgsLength as i32
            - PropertyCallbackInfo_Boolean::kFirstOptionalArgument as i32) as u32;
    pub const kMandatoryApiArgsLength: PropertyCallbackInfo_Boolean_Enum =
        (PropertyCallbackInfo_Boolean::kMandatoryArgsLength as i32
            - PropertyCallbackInfo_Boolean::kFirstApiArgumentIndex as i32) as u32;
    pub const kFullApiArgsLength: PropertyCallbackInfo_Boolean_Enum =
        (PropertyCallbackInfo_Boolean::kFullArgsLength as i32
            - PropertyCallbackInfo_Boolean::kFirstApiArgumentIndex as i32) as u32;
}

pub type PropertyCallbackInfo_Integer_Enum = u32;
impl PropertyCallbackInfo_Integer {
    pub const kPropertyKeyIndex: PropertyCallbackInfo_Integer_Enum = 0;
    pub const kFrameSPIndex: PropertyCallbackInfo_Integer_Enum = 1;
    pub const kFrameTypeIndex: PropertyCallbackInfo_Integer_Enum = 2;
    pub const kFrameConstantPoolIndex: PropertyCallbackInfo_Integer_Enum = 3;
    pub const kFrameFPIndex: PropertyCallbackInfo_Integer_Enum =
        (PropertyCallbackInfo_Integer::kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const kFramePCIndex: PropertyCallbackInfo_Integer_Enum = 4;
    pub const kFirstApiArgumentIndex: PropertyCallbackInfo_Integer_Enum = 5;
    pub const kIsolateIndex: PropertyCallbackInfo_Integer_Enum = PropertyCallbackInfo_Integer::kFirstApiArgumentIndex;
    pub const kReturnValueIndex: PropertyCallbackInfo_Integer_Enum = 6;
    pub const kCallbackInfoIndex: PropertyCallbackInfo_Integer_Enum = 7;
    pub const kHolderIndex: PropertyCallbackInfo_Integer_Enum = 8;
    pub const kFirstOptionalArgument: PropertyCallbackInfo_Integer_Enum = 9;
    pub const kShouldThrowOnErrorIndex: PropertyCallbackInfo_Integer_Enum =
        PropertyCallbackInfo_Integer::kFirstOptionalArgument;
    pub const kValueIndex: PropertyCallbackInfo_Integer_Enum = 10;
    pub const kFullArgsLength: PropertyCallbackInfo_Integer_Enum = 11;
    pub const kMandatoryArgsLength: PropertyCallbackInfo_Integer_Enum =
        PropertyCallbackInfo_Integer::kFirstOptionalArgument;
    pub const kOptionalArgsLength: PropertyCallbackInfo_Integer_Enum =
        (PropertyCallbackInfo_Integer::kFullArgsLength as i32
            - PropertyCallbackInfo_Integer::kFirstOptionalArgument as i32) as u32;
    pub const kMandatoryApiArgsLength: PropertyCallbackInfo_Integer_Enum =
        (PropertyCallbackInfo_Integer::kMandatoryArgsLength as i32
            - PropertyCallbackInfo_Integer::kFirstApiArgumentIndex as i32) as u32;
    pub const kFullApiArgsLength: PropertyCallbackInfo_Integer_Enum =
        (PropertyCallbackInfo_Integer::kFullArgsLength as i32
            - PropertyCallbackInfo_Integer::kFirstApiArgumentIndex as i32) as u32;
}

pub type PropertyCallbackInfo_Value_Enum = u32;
impl PropertyCallbackInfo_Value {
    pub const kPropertyKeyIndex: PropertyCallbackInfo_Value_Enum = 0;
    pub const kFrameSPIndex: PropertyCallbackInfo_Value_Enum = 1;
    pub const kFrameTypeIndex: PropertyCallbackInfo_Value_Enum = 2;
    pub const kFrameConstantPoolIndex: PropertyCallbackInfo_Value_Enum = 3;
    pub const kFrameFPIndex: PropertyCallbackInfo_Value_Enum =
        (PropertyCallbackInfo_Value::kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const kFramePCIndex: PropertyCallbackInfo_Value_Enum = 4;
    pub const kFirstApiArgumentIndex: PropertyCallbackInfo_Value_Enum = 5;
    pub const kIsolateIndex: PropertyCallbackInfo_Value_Enum = PropertyCallbackInfo_Value::kFirstApiArgumentIndex;
    pub const kReturnValueIndex: PropertyCallbackInfo_Value_Enum = 6;
    pub const kCallbackInfoIndex: PropertyCallbackInfo_Value_Enum = 7;
    pub const kHolderIndex: PropertyCallbackInfo_Value_Enum = 8;
    pub const kFirstOptionalArgument: PropertyCallbackInfo_Value_Enum = 9;
    pub const kShouldThrowOnErrorIndex: PropertyCallbackInfo_Value_Enum =
        PropertyCallbackInfo_Value::kFirstOptionalArgument;
    pub const kValueIndex: PropertyCallbackInfo_Value_Enum = 10;
    pub const kFullArgsLength: PropertyCallbackInfo_Value_Enum = 11;
    pub const kMandatoryArgsLength: PropertyCallbackInfo_Value_Enum =
        PropertyCallbackInfo_Value::kFirstOptionalArgument;
    pub const kOptionalArgsLength: PropertyCallbackInfo_Value_Enum = (PropertyCallbackInfo_Value::kFullArgsLength
        as i32
        - PropertyCallbackInfo_Value::kFirstOptionalArgument as i32)
        as u32;
    pub const kMandatoryApiArgsLength: PropertyCallbackInfo_Value_Enum =
        (PropertyCallbackInfo_Value::kMandatoryArgsLength as i32
            - PropertyCallbackInfo_Value::kFirstApiArgumentIndex as i32) as u32;
    pub const kFullApiArgsLength: PropertyCallbackInfo_Value_Enum = (PropertyCallbackInfo_Value::kFullArgsLength as i32
        - PropertyCallbackInfo_Value::kFirstApiArgumentIndex as i32)
        as u32;
}

pub type PropertyCallbackInfo_void_Enum = u32;
impl PropertyCallbackInfo_void {
    pub const kPropertyKeyIndex: PropertyCallbackInfo_void_Enum = 0;
    pub const kFrameSPIndex: PropertyCallbackInfo_void_Enum = 1;
    pub const kFrameTypeIndex: PropertyCallbackInfo_void_Enum = 2;
    pub const kFrameConstantPoolIndex: PropertyCallbackInfo_void_Enum = 3;
    pub const kFrameFPIndex: PropertyCallbackInfo_void_Enum =
        (PropertyCallbackInfo_void::kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const kFramePCIndex: PropertyCallbackInfo_void_Enum = 4;
    pub const kFirstApiArgumentIndex: PropertyCallbackInfo_void_Enum = 5;
    pub const kIsolateIndex: PropertyCallbackInfo_void_Enum = PropertyCallbackInfo_void::kFirstApiArgumentIndex;
    pub const kReturnValueIndex: PropertyCallbackInfo_void_Enum = 6;
    pub const kCallbackInfoIndex: PropertyCallbackInfo_void_Enum = 7;
    pub const kHolderIndex: PropertyCallbackInfo_void_Enum = 8;
    pub const kFirstOptionalArgument: PropertyCallbackInfo_void_Enum = 9;
    pub const kShouldThrowOnErrorIndex: PropertyCallbackInfo_void_Enum =
        PropertyCallbackInfo_void::kFirstOptionalArgument;
    pub const kValueIndex: PropertyCallbackInfo_void_Enum = 10;
    pub const kFullArgsLength: PropertyCallbackInfo_void_Enum = 11;
    pub const kMandatoryArgsLength: PropertyCallbackInfo_void_Enum = PropertyCallbackInfo_void::kFirstOptionalArgument;
    pub const kOptionalArgsLength: PropertyCallbackInfo_void_Enum = (PropertyCallbackInfo_void::kFullArgsLength as i32
        - PropertyCallbackInfo_void::kFirstOptionalArgument as i32)
        as u32;
    pub const kMandatoryApiArgsLength: PropertyCallbackInfo_void_Enum =
        (PropertyCallbackInfo_void::kMandatoryArgsLength as i32
            - PropertyCallbackInfo_void::kFirstApiArgumentIndex as i32) as u32;
    pub const kFullApiArgsLength: PropertyCallbackInfo_void_Enum = (PropertyCallbackInfo_void::kFullArgsLength as i32
        - PropertyCallbackInfo_void::kFirstApiArgumentIndex as i32)
        as u32;
}

impl ReturnValue_Array {
    #[inline(always)]
    pub unsafe fn new(slot: *mut usize) -> Self { Self { value_: slot } }
}

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn new(slot: *mut usize) -> Self { Self { value_: slot } }
}

impl ReturnValue_Integer {
    #[inline(always)]
    pub unsafe fn new(slot: *mut usize) -> Self { Self { value_: slot } }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn new(slot: *mut usize) -> Self { Self { value_: slot } }
}

impl ReturnValue_void {
    #[inline(always)]
    pub unsafe fn new(slot: *mut usize) -> Self { Self { value_: slot } }
}

impl ReturnValue_Array {
    #[inline(always)]
    pub unsafe fn SetInternal(this: *mut Self, value: usize) {
        // Ensure that the upper 32-bits are not modified. Compiler should be
        // able to optimize this to a store of a lower 32-bits of the value.
        // This is fine since the callback can return only JavaScript values which
        // are either Smis or heap objects allocated in the main cage.
        *(*this).value_ = Internals::DecompressTaggedField(*(*this).value_, Internals::CompressTagged(value));
    }
}

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn SetInternal(this: *mut Self, value: usize) {
        // Ensure that the upper 32-bits are not modified. Compiler should be
        // able to optimize this to a store of a lower 32-bits of the value.
        // This is fine since the callback can return only JavaScript values which
        // are either Smis or heap objects allocated in the main cage.
        *(*this).value_ = Internals::DecompressTaggedField(*(*this).value_, Internals::CompressTagged(value));
    }
}

impl ReturnValue_Integer {
    #[inline(always)]
    pub unsafe fn SetInternal(this: *mut Self, value: usize) {
        // Ensure that the upper 32-bits are not modified. Compiler should be
        // able to optimize this to a store of a lower 32-bits of the value.
        // This is fine since the callback can return only JavaScript values which
        // are either Smis or heap objects allocated in the main cage.
        *(*this).value_ = Internals::DecompressTaggedField(*(*this).value_, Internals::CompressTagged(value));
    }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn SetInternal(this: *mut Self, value: usize) {
        // Ensure that the upper 32-bits are not modified. Compiler should be
        // able to optimize this to a store of a lower 32-bits of the value.
        // This is fine since the callback can return only JavaScript values which
        // are either Smis or heap objects allocated in the main cage.
        *(*this).value_ = Internals::DecompressTaggedField(*(*this).value_, Internals::CompressTagged(value));
    }

    #[inline(always)]
    pub unsafe fn Set_Value_Global_Value_ref(this: *mut Self, handle: *const Global_Value) {
        if (*handle).base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, (*handle).base.base.ptr());
        }
    }
}

impl ReturnValue_Array {
    #[inline(always)]
    pub unsafe fn Set_Array(this: *mut Self, handle: Local_Array) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }
}

impl ReturnValue_Integer {
    #[inline(always)]
    pub unsafe fn Set_Integer(this: *mut Self, handle: Local_Integer) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn Set_Array(this: *mut Self, handle: Local_Array) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_ArrayBuffer(this: *mut Self, handle: Local_ArrayBuffer) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_ArrayBufferBase(this: *mut Self, handle: Local_ArrayBufferBase) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_BigInt(this: *mut Self, handle: Local_BigInt) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Boolean(this: *mut Self, handle: Local_Boolean) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_External(this: *mut Self, handle: Local_External) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Function(this: *mut Self, handle: Local_Function) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Number(this: *mut Self, handle: Local_Number) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Object(this: *mut Self, handle: Local_Object) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Primitive(this: *mut Self, handle: Local_Primitive) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Promise(this: *mut Self, handle: Local_Promise) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_String_(this: *mut Self, handle: Local_String_) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set_Value(this: *mut Self, handle: Local_Value) {
        if handle.base.base.IsEmpty() {
            Self::SetDefaultValue(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn SetNonEmpty_Integer(this: *mut Self, handle: Local_Integer) {
        Self::SetInternal(this, handle.base.base.ptr());
    }

    #[inline(always)]
    pub unsafe fn SetNonEmpty_Number(this: *mut Self, handle: Local_Number) {
        Self::SetInternal(this, handle.base.base.ptr());
    }

    #[inline(always)]
    pub unsafe fn Set(this: *mut Self, i: f64) { Self::SetNonEmpty_Number(this, Number::New((*this).GetIsolate(), i)); }

    #[inline(always)]
    pub unsafe fn Set_i32(this: *mut Self, i: i32) {
        let result = Internals::TryIntegralToSmi_i32(i);
        if result.__Cr_to_bool_const_8ddb6() {
            Self::SetInternal(this, *optional_usize::__Cr_op_deref_const_fee27(&raw const result));
            return;
        }
        Self::SetNonEmpty_Integer(this, Integer::New((*this).GetIsolate(), i));
    }

    #[inline(always)]
    pub unsafe fn Set_isize(this: *mut Self, i: isize) {
        let result = Internals::TryIntegralToSmi_isize(i);
        if result.__Cr_to_bool_const_8ddb6() {
            Self::SetInternal(this, *optional_usize::__Cr_op_deref_const_fee27(&raw const result));
            return;
        }
        Self::SetNonEmpty_Number(this, Number::New((*this).GetIsolate(), i as f64));
    }

    #[inline(always)]
    pub unsafe fn Set_u32(this: *mut Self, i: u32) {
        let result = Internals::TryIntegralToSmi_u32(i);
        if result.__Cr_to_bool_const_8ddb6() {
            Self::SetInternal(this, *optional_usize::__Cr_op_deref_const_fee27(&raw const result));
            return;
        }
        Self::SetNonEmpty_Integer(this, Integer::NewFromUnsigned((*this).GetIsolate(), i));
    }
}

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn Set(this: *mut Self, value: bool) {
        Self::SetInternal(
            this,
            if value { Internals_StaticReadOnlyRoot::kTrueValue } else { Internals_StaticReadOnlyRoot::kFalseValue }
                as usize,
        );
    }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn Set_bool(this: *mut Self, value: bool) {
        Self::SetInternal(
            this,
            if value { Internals_StaticReadOnlyRoot::kTrueValue } else { Internals_StaticReadOnlyRoot::kFalseValue }
                as usize,
        );
    }
}

impl ReturnValue_Array {
    #[inline(always)]
    pub unsafe fn SetDefaultValue(this: *mut Self) {
        Self::SetInternal(this, Internals_StaticReadOnlyRoot::kUndefinedValue as usize);
    }
}

impl ReturnValue_Integer {
    #[inline(always)]
    pub unsafe fn SetDefaultValue(this: *mut Self) { Self::SetInternal(this, Internals::IntegralToSmi_i32(0)); }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn SetDefaultValue(this: *mut Self) {
        Self::SetInternal(this, Internals_StaticReadOnlyRoot::kUndefinedValue as usize);
    }

    #[inline(always)]
    pub unsafe fn SetNull(this: *mut Self) {
        Self::SetInternal(this, Internals_StaticReadOnlyRoot::kNullValue as usize);
    }

    #[inline(always)]
    pub unsafe fn SetUndefined(this: *mut Self) {
        Self::SetInternal(this, Internals_StaticReadOnlyRoot::kUndefinedValue as usize);
    }
}

impl ReturnValue_Array {
    #[inline(always)]
    pub unsafe fn GetIsolate(self) -> *mut Isolate {
        *(self.value_.offset(Self::kIsolateValueIndex as isize) as *mut *mut Isolate)
    }
}

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn GetIsolate(self) -> *mut Isolate {
        *(self.value_.offset(Self::kIsolateValueIndex as isize) as *mut *mut Isolate)
    }
}

impl ReturnValue_Integer {
    #[inline(always)]
    pub unsafe fn GetIsolate(self) -> *mut Isolate {
        *(self.value_.offset(Self::kIsolateValueIndex as isize) as *mut *mut Isolate)
    }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn GetIsolate(self) -> *mut Isolate {
        *(self.value_.offset(Self::kIsolateValueIndex as isize) as *mut *mut Isolate)
    }
}

impl ReturnValue_void {
    #[inline(always)]
    pub unsafe fn GetIsolate(self) -> *mut Isolate {
        *(self.value_.offset(Self::kIsolateValueIndex as isize) as *mut *mut Isolate)
    }
}

impl ReturnValue_Array {
    #[inline(always)]
    pub unsafe fn Get(self) -> Local_Value {
        Local_Value::New(self.GetIsolate(), ValueHelper::SlotAsValue_Value_1_usize(self.value_))
    }
}

impl ReturnValue_Boolean {
    #[inline(always)]
    pub unsafe fn Get(self) -> Local_Value {
        Local_Value::New(self.GetIsolate(), ValueHelper::SlotAsValue_Value_1_usize(self.value_))
    }
}

impl ReturnValue_Integer {
    #[inline(always)]
    pub unsafe fn Get(self) -> Local_Value {
        Local_Value::New(self.GetIsolate(), ValueHelper::SlotAsValue_Value_1_usize(self.value_))
    }
}

impl ReturnValue_Value {
    #[inline(always)]
    pub unsafe fn Get(self) -> Local_Value {
        Local_Value::New(self.GetIsolate(), ValueHelper::SlotAsValue_Value_1_usize(self.value_))
    }
}

impl ReturnValue_void {
    #[inline(always)]
    pub unsafe fn Get(self) -> Local_Value {
        Local_Value::New(self.GetIsolate(), ValueHelper::SlotAsValue_Value_1_usize(self.value_))
    }
}

impl FunctionCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn op_index(this: *const Self, i: i32) -> Local_Value {
        if i < 0 || Self::Length(this) <= i {
            return Local_Value::new_Primitive(Undefined(Self::GetIsolate(this)));
        }
        Local_Value::FromSlot(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize)
                .offset(Self::kFirstJSArgumentIndex.wrapping_add(i) as isize),
        )
    }
}

impl FunctionCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn op_index(this: *const Self, i: i32) -> Local_Value {
        if i < 0 || Self::Length(this) <= i {
            return Local_Value::new_Primitive(Undefined(Self::GetIsolate(this)));
        }
        Local_Value::FromSlot(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize)
                .offset(Self::kFirstJSArgumentIndex.wrapping_add(i) as isize),
        )
    }
}

impl FunctionCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn This(this: *const Self) -> Local_Object {
        Local_Object::FromSlot(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kReceiverIndex as isize),
        )
    }
}

impl FunctionCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn This(this: *const Self) -> Local_Object {
        Local_Object::FromSlot(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kReceiverIndex as isize),
        )
    }
}

impl FunctionCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn DataV2(this: *const Self) -> Local_Data {
        let target = Local_Data::FromSlot(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kTargetIndex as isize),
        );
        GetFunctionTemplateDataV2(Self::GetIsolate(this), target)
    }
}

impl FunctionCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn DataV2(this: *const Self) -> Local_Data {
        let target = Local_Data::FromSlot(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kTargetIndex as isize),
        );
        GetFunctionTemplateDataV2(Self::GetIsolate(this), target)
    }
}

impl FunctionCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate {
        *(&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kIsolateIndex as isize) as *mut Isolate
    }
}

impl FunctionCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate {
        *(&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kIsolateIndex as isize) as *mut Isolate
    }
}

impl FunctionCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn GetReturnValue(this: *const Self) -> ReturnValue_Value {
        ReturnValue_Value::new(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kReturnValueIndex as isize),
        )
    }
}

impl FunctionCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn GetReturnValue(this: *const Self) -> ReturnValue_void {
        ReturnValue_void::new(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kReturnValueIndex as isize),
        )
    }
}

impl FunctionCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn IsConstructCall(this: *const Self) -> bool {
        Internals::SmiValue(
            *(&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(Self::kFrameTypeIndex as isize),
        ) == Internals::kFrameTypeApiConstructExit
    }

    #[inline(always)]
    pub unsafe fn Length(this: *const Self) -> i32 { (*(this as *mut Self)).values_[0] as i32 }
}

impl FunctionCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn Length(this: *const Self) -> i32 { (*(this as *mut Self)).values_[0] as i32 }
}

impl PropertyCallbackInfo_Array {
    #[inline(always)]
    pub unsafe fn IsNamed(this: *const Self) -> bool {
        Internals::SmiValue(
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kFrameTypeIndex as isize),
        ) == Internals::kFrameTypeApiNamedAccessorExit
    }
}

impl PropertyCallbackInfo_Boolean {
    #[inline(always)]
    pub unsafe fn IsNamed(this: *const Self) -> bool {
        Internals::SmiValue(
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kFrameTypeIndex as isize),
        ) == Internals::kFrameTypeApiNamedAccessorExit
    }
}

impl PropertyCallbackInfo_Integer {
    #[inline(always)]
    pub unsafe fn IsNamed(this: *const Self) -> bool {
        Internals::SmiValue(
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kFrameTypeIndex as isize),
        ) == Internals::kFrameTypeApiNamedAccessorExit
    }
}

impl PropertyCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn IsNamed(this: *const Self) -> bool {
        Internals::SmiValue(
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kFrameTypeIndex as isize),
        ) == Internals::kFrameTypeApiNamedAccessorExit
    }
}

impl PropertyCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn IsNamed(this: *const Self) -> bool {
        Internals::SmiValue(
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kFrameTypeIndex as isize),
        ) == Internals::kFrameTypeApiNamedAccessorExit
    }
}

impl PropertyCallbackInfo_Array {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate {
        *((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kIsolateIndex as isize)
            as *mut *mut Isolate)
    }
}

impl PropertyCallbackInfo_Boolean {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate {
        *((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kIsolateIndex as isize)
            as *mut *mut Isolate)
    }
}

impl PropertyCallbackInfo_Integer {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate {
        *((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kIsolateIndex as isize)
            as *mut *mut Isolate)
    }
}

impl PropertyCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate {
        *((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kIsolateIndex as isize)
            as *mut *mut Isolate)
    }
}

impl PropertyCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn GetIsolate(this: *const Self) -> *mut Isolate {
        *((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kIsolateIndex as isize)
            as *mut *mut Isolate)
    }
}

impl PropertyCallbackInfo_Array {
    #[inline(always)]
    pub unsafe fn DataV2(this: *const Self) -> Local_Data {
        let callback_info =
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kCallbackInfoIndex as isize);
        let data = Internals::ReadTaggedPointerField(callback_info, Internals::kCallbackInfoDataOffset);
        Local_Data::New(Self::GetIsolate(this), data)
    }
}

impl PropertyCallbackInfo_Boolean {
    #[inline(always)]
    pub unsafe fn DataV2(this: *const Self) -> Local_Data {
        let callback_info =
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kCallbackInfoIndex as isize);
        let data = Internals::ReadTaggedPointerField(callback_info, Internals::kCallbackInfoDataOffset);
        Local_Data::New(Self::GetIsolate(this), data)
    }
}

impl PropertyCallbackInfo_Integer {
    #[inline(always)]
    pub unsafe fn DataV2(this: *const Self) -> Local_Data {
        let callback_info =
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kCallbackInfoIndex as isize);
        let data = Internals::ReadTaggedPointerField(callback_info, Internals::kCallbackInfoDataOffset);
        Local_Data::New(Self::GetIsolate(this), data)
    }
}

impl PropertyCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn DataV2(this: *const Self) -> Local_Data {
        let callback_info =
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kCallbackInfoIndex as isize);
        let data = Internals::ReadTaggedPointerField(callback_info, Internals::kCallbackInfoDataOffset);
        Local_Data::New(Self::GetIsolate(this), data)
    }
}

impl PropertyCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn DataV2(this: *const Self) -> Local_Data {
        let callback_info =
            *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kCallbackInfoIndex as isize);
        let data = Internals::ReadTaggedPointerField(callback_info, Internals::kCallbackInfoDataOffset);
        Local_Data::New(Self::GetIsolate(this), data)
    }
}

impl PropertyCallbackInfo_Array {
    #[inline(always)]
    pub unsafe fn Holder(this: *const Self) -> Local_Object {
        Local_Object::FromSlot(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kHolderIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Boolean {
    #[inline(always)]
    pub unsafe fn Holder(this: *const Self) -> Local_Object {
        Local_Object::FromSlot(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kHolderIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Integer {
    #[inline(always)]
    pub unsafe fn Holder(this: *const Self) -> Local_Object {
        Local_Object::FromSlot(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kHolderIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn Holder(this: *const Self) -> Local_Object {
        Local_Object::FromSlot(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kHolderIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn Holder(this: *const Self) -> Local_Object {
        Local_Object::FromSlot(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kHolderIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Array {
    #[inline(always)]
    pub unsafe fn GetReturnValue(this: *const Self) -> ReturnValue_Array {
        ReturnValue_Array::new(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kReturnValueIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Boolean {
    #[inline(always)]
    pub unsafe fn GetReturnValue(this: *const Self) -> ReturnValue_Boolean {
        ReturnValue_Boolean::new(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kReturnValueIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Integer {
    #[inline(always)]
    pub unsafe fn GetReturnValue(this: *const Self) -> ReturnValue_Integer {
        ReturnValue_Integer::new(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kReturnValueIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn GetReturnValue(this: *const Self) -> ReturnValue_Value {
        ReturnValue_Value::new(
            (&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kReturnValueIndex as isize),
        )
    }
}

impl PropertyCallbackInfo_Array {
    #[inline(always)]
    pub unsafe fn ShouldThrowOnError(this: *const Self) -> bool { false }
}

impl PropertyCallbackInfo_Boolean {
    #[inline(always)]
    pub unsafe fn ShouldThrowOnError(this: *const Self) -> bool {
        if *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kShouldThrowOnErrorIndex as isize)
            != Internals::IntegralToSmi_i32(Internals::kInferShouldThrowMode)
        {
            return *(&raw mut (*(this as *mut Self)).args_ as *mut usize)
                .offset(Self::kShouldThrowOnErrorIndex as isize)
                != Internals::IntegralToSmi_i32(Internals::kDontThrow);
        }
        ShouldThrowOnError(Self::GetIsolate(this) as *mut crate::src::execution::isolate::Isolate)
    }
}

impl PropertyCallbackInfo_Integer {
    #[inline(always)]
    pub unsafe fn ShouldThrowOnError(this: *const Self) -> bool { false }
}

impl PropertyCallbackInfo_Value {
    #[inline(always)]
    pub unsafe fn ShouldThrowOnError(this: *const Self) -> bool { false }
}

impl PropertyCallbackInfo_void {
    #[inline(always)]
    pub unsafe fn ShouldThrowOnError(this: *const Self) -> bool {
        if *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(Self::kShouldThrowOnErrorIndex as isize)
            != Internals::IntegralToSmi_i32(Internals::kInferShouldThrowMode)
        {
            return *(&raw mut (*(this as *mut Self)).args_ as *mut usize)
                .offset(Self::kShouldThrowOnErrorIndex as isize)
                != Internals::IntegralToSmi_i32(Internals::kDontThrow);
        }
        ShouldThrowOnError(Self::GetIsolate(this) as *mut crate::src::execution::isolate::Isolate)
    }
}
