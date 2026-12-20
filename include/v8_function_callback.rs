// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Integer, Number, Primitive, Undefined};
use crate::include::v8_value::Value;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::api::api::{GetFunctionTemplateDataV2, ShouldThrowOnError};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValue<T> {
    pub value_: *mut usize,
    pub _of: std::marker::PhantomData<T>,
}

/// See FunctionCallbackInfo.
pub const kIsolateValueIndex: i32 = -1;

/// *
/// The argument information given to function call callbacks.  This
/// class provides access to information about the context of the call,
/// including the receiver, the number and values of arguments, and
/// the holder of the function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackInfo<F> {
    /// Declare as mutable to let GC modify the contents of the slots even though
    /// it's not possible to change values via this class.
    /// Define the array size as 1 to make it clear that we are going to access
    /// it out-of-bounds from both sides anyway.
    pub values_: [usize; 1],
    pub _of: std::marker::PhantomData<F>,
}

/// Frame block, matches the layout of ApiCallbackExitFrame.
/// See ApiCallbackExitFrameConstants.
pub type FunctionCallbackInfo_Value_Enum = i32;
impl FunctionCallbackInfo<Value> {
    //
    // Optional frame arguments block (exists only for API_CONSTRUCT_EXIT
    // frame).

    /// Frame arguments block.
    pub const FunctionCallbackInfo_Value_Enum_kNewTargetIndex: FunctionCallbackInfo_Value_Enum = -1;
    //
    // Mandatory part, exists for both API_CALLBACK_EXIT and API_CONSTRUCT_EXIT
    // frames.
    //

    /// Frame arguments block.
    pub const FunctionCallbackInfo_Value_Enum_kArgcIndex: FunctionCallbackInfo_Value_Enum = 0;
    /// Regular ExitFrame structure.
    pub const FunctionCallbackInfo_Value_Enum_kFrameSPIndex: FunctionCallbackInfo_Value_Enum = 1;
    pub const FunctionCallbackInfo_Value_Enum_kFrameTypeIndex: FunctionCallbackInfo_Value_Enum = 2;
    /// Optional, see I::kFrameCPSlotCount.
    pub const FunctionCallbackInfo_Value_Enum_kFrameConstantPoolIndex: FunctionCallbackInfo_Value_Enum = 3;
    pub const FunctionCallbackInfo_Value_Enum_kFrameFPIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kFrameConstantPoolIndex + Internals::kFrameCPSlotCount;
    pub const FunctionCallbackInfo_Value_Enum_kFramePCIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kFrameFPIndex + 1;
    /// Api arguments block, starts at kFirstArgumentIndex.
    pub const FunctionCallbackInfo_Value_Enum_kFirstApiArgumentIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kFramePCIndex + 1;
    pub const FunctionCallbackInfo_Value_Enum_kIsolateIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kFirstApiArgumentIndex;
    pub const FunctionCallbackInfo_Value_Enum_kReturnValueIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kIsolateIndex + 1;
    pub const FunctionCallbackInfo_Value_Enum_kContextIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kReturnValueIndex + 1;
    pub const FunctionCallbackInfo_Value_Enum_kTargetIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kContextIndex + 1;
    /// JS args block, starts at kFrameFirstImplicitArgsIndex.
    pub const FunctionCallbackInfo_Value_Enum_kReceiverIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kTargetIndex + 1;
    pub const FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kReceiverIndex + 1;
    /// Mandatory part includes receiver.
    pub const FunctionCallbackInfo_Value_Enum_kArgsLength: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kReceiverIndex + 1;
    /// Optional part size (exists only for API_CONSTRUCT_EXIT frame).
    pub const FunctionCallbackInfo_Value_Enum_kOptionalArgsLength: FunctionCallbackInfo_Value_Enum = 1;
    /// The length of just Api arguments part.
    pub const FunctionCallbackInfo_Value_Enum_kApiArgsLength: FunctionCallbackInfo_Value_Enum =
        Self::FunctionCallbackInfo_Value_Enum_kReceiverIndex
            - Self::FunctionCallbackInfo_Value_Enum_kFirstApiArgumentIndex;
}

pub type FunctionCallbackInfo_void_Enum = i32;
impl FunctionCallbackInfo<()> {
    //
    // Optional frame arguments block (exists only for API_CONSTRUCT_EXIT
    // frame).

    /// Frame arguments block.
    pub const FunctionCallbackInfo_void_Enum_kNewTargetIndex: FunctionCallbackInfo_void_Enum = -1;
    //
    // Mandatory part, exists for both API_CALLBACK_EXIT and API_CONSTRUCT_EXIT
    // frames.
    //

    /// Frame arguments block.
    pub const FunctionCallbackInfo_void_Enum_kArgcIndex: FunctionCallbackInfo_void_Enum = 0;
    /// Regular ExitFrame structure.
    pub const FunctionCallbackInfo_void_Enum_kFrameSPIndex: FunctionCallbackInfo_void_Enum = 1;
    pub const FunctionCallbackInfo_void_Enum_kFrameTypeIndex: FunctionCallbackInfo_void_Enum = 2;
    /// Optional, see I::kFrameCPSlotCount.
    pub const FunctionCallbackInfo_void_Enum_kFrameConstantPoolIndex: FunctionCallbackInfo_void_Enum = 3;
    pub const FunctionCallbackInfo_void_Enum_kFrameFPIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kFrameConstantPoolIndex + Internals::kFrameCPSlotCount;
    pub const FunctionCallbackInfo_void_Enum_kFramePCIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kFrameFPIndex + 1;
    /// Api arguments block, starts at kFirstArgumentIndex.
    pub const FunctionCallbackInfo_void_Enum_kFirstApiArgumentIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kFramePCIndex + 1;
    pub const FunctionCallbackInfo_void_Enum_kIsolateIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kFirstApiArgumentIndex;
    pub const FunctionCallbackInfo_void_Enum_kReturnValueIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kIsolateIndex + 1;
    pub const FunctionCallbackInfo_void_Enum_kContextIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kReturnValueIndex + 1;
    pub const FunctionCallbackInfo_void_Enum_kTargetIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kContextIndex + 1;
    /// JS args block, starts at kFrameFirstImplicitArgsIndex.
    pub const FunctionCallbackInfo_void_Enum_kReceiverIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kTargetIndex + 1;
    pub const FunctionCallbackInfo_void_Enum_kFirstJSArgumentIndex: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kReceiverIndex + 1;
    /// Mandatory part includes receiver.
    pub const FunctionCallbackInfo_void_Enum_kArgsLength: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kReceiverIndex + 1;
    /// Optional part size (exists only for API_CONSTRUCT_EXIT frame).
    pub const FunctionCallbackInfo_void_Enum_kOptionalArgsLength: FunctionCallbackInfo_void_Enum = 1;
    /// The length of just Api arguments part.
    pub const FunctionCallbackInfo_void_Enum_kApiArgsLength: FunctionCallbackInfo_void_Enum =
        Self::FunctionCallbackInfo_void_Enum_kReceiverIndex
            - Self::FunctionCallbackInfo_void_Enum_kFirstApiArgumentIndex;
}

impl FunctionCallbackInfo<Value> {
    #[inline]
    pub unsafe fn address_of_first_argument(this: *const Self) -> *mut usize {
        (&raw mut (*(this as *mut Self)).values_ as *mut usize)
            .offset(Self::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex as isize)
    }

    /// * Indicates whether this is a regular call or a construct call.
    #[inline(always)]
    pub unsafe fn IsConstructCall(this: *const Self) -> bool {
        Internals::SmiValue(
            *(&raw mut (*(this as *mut Self)).values_ as *mut usize)
                .offset(Self::FunctionCallbackInfo_Value_Enum_kFrameTypeIndex as isize),
        ) == Internals::kFrameTypeApiConstructExit
    }
}

/// *
/// The information passed to a property callback about the context
/// of the property access.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackInfo<T> {
    /// Declare as mutable to let GC modify the contents of the slots even though
    /// it's not possible to change values via this class.
    /// Define the array size as 1 to make it clear that we are going to access
    /// it out-of-bounds anyway.
    pub args_: [usize; 1],
    pub _of: std::marker::PhantomData<T>,
}

/// Frame block, matches the layout of ApiAccessorExitFrame.
/// See ApiAccessorExitFrameConstants.
pub type PropertyCallbackInfo_Array_Enum = u32;
impl PropertyCallbackInfo<Array> {
    /// Frame arguments block.
    pub const PropertyCallbackInfo_Array_Enum_kPropertyKeyIndex: PropertyCallbackInfo_Array_Enum = 0;
    /// Regular ExitFrame structure.
    pub const PropertyCallbackInfo_Array_Enum_kFrameSPIndex: PropertyCallbackInfo_Array_Enum = 1;
    pub const PropertyCallbackInfo_Array_Enum_kFrameTypeIndex: PropertyCallbackInfo_Array_Enum = 2;
    /// Optional, see I::kFrameCPSlotCount.
    pub const PropertyCallbackInfo_Array_Enum_kFrameConstantPoolIndex: PropertyCallbackInfo_Array_Enum = 3;
    pub const PropertyCallbackInfo_Array_Enum_kFrameFPIndex: PropertyCallbackInfo_Array_Enum =
        (Self::PropertyCallbackInfo_Array_Enum_kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const PropertyCallbackInfo_Array_Enum_kFramePCIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kFrameFPIndex + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const PropertyCallbackInfo_Array_Enum_kFirstApiArgumentIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kFramePCIndex + 1;
    pub const PropertyCallbackInfo_Array_Enum_kIsolateIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kFirstApiArgumentIndex;
    pub const PropertyCallbackInfo_Array_Enum_kReturnValueIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kIsolateIndex + 1;
    pub const PropertyCallbackInfo_Array_Enum_kCallbackInfoIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kReturnValueIndex + 1;
    pub const PropertyCallbackInfo_Array_Enum_kHolderIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kCallbackInfoIndex + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    ///
    pub const PropertyCallbackInfo_Array_Enum_kFirstOptionalArgument: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kHolderIndex + 1;
    pub const PropertyCallbackInfo_Array_Enum_kShouldThrowOnErrorIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kFirstOptionalArgument;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const PropertyCallbackInfo_Array_Enum_kValueIndex: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kShouldThrowOnErrorIndex + 1;
    pub const PropertyCallbackInfo_Array_Enum_kFullArgsLength: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kValueIndex + 1;
    pub const PropertyCallbackInfo_Array_Enum_kMandatoryArgsLength: PropertyCallbackInfo_Array_Enum =
        Self::PropertyCallbackInfo_Array_Enum_kFirstOptionalArgument;
    pub const PropertyCallbackInfo_Array_Enum_kOptionalArgsLength: PropertyCallbackInfo_Array_Enum =
        (Self::PropertyCallbackInfo_Array_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Array_Enum_kFirstOptionalArgument as i32) as u32;
    /// Various lengths of just Api arguments part.
    pub const PropertyCallbackInfo_Array_Enum_kMandatoryApiArgsLength: PropertyCallbackInfo_Array_Enum =
        (Self::PropertyCallbackInfo_Array_Enum_kMandatoryArgsLength as i32
            - Self::PropertyCallbackInfo_Array_Enum_kFirstApiArgumentIndex as i32) as u32;
    pub const PropertyCallbackInfo_Array_Enum_kFullApiArgsLength: PropertyCallbackInfo_Array_Enum =
        (Self::PropertyCallbackInfo_Array_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Array_Enum_kFirstApiArgumentIndex as i32) as u32;
}

pub type PropertyCallbackInfo_Boolean_Enum = u32;
impl PropertyCallbackInfo<Boolean> {
    /// Frame arguments block.
    pub const PropertyCallbackInfo_Boolean_Enum_kPropertyKeyIndex: PropertyCallbackInfo_Boolean_Enum = 0;
    /// Regular ExitFrame structure.
    pub const PropertyCallbackInfo_Boolean_Enum_kFrameSPIndex: PropertyCallbackInfo_Boolean_Enum = 1;
    pub const PropertyCallbackInfo_Boolean_Enum_kFrameTypeIndex: PropertyCallbackInfo_Boolean_Enum = 2;
    /// Optional, see I::kFrameCPSlotCount.
    pub const PropertyCallbackInfo_Boolean_Enum_kFrameConstantPoolIndex: PropertyCallbackInfo_Boolean_Enum = 3;
    pub const PropertyCallbackInfo_Boolean_Enum_kFrameFPIndex: PropertyCallbackInfo_Boolean_Enum =
        (Self::PropertyCallbackInfo_Boolean_Enum_kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const PropertyCallbackInfo_Boolean_Enum_kFramePCIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kFrameFPIndex + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const PropertyCallbackInfo_Boolean_Enum_kFirstApiArgumentIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kFramePCIndex + 1;
    pub const PropertyCallbackInfo_Boolean_Enum_kIsolateIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kFirstApiArgumentIndex;
    pub const PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kIsolateIndex + 1;
    pub const PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kReturnValueIndex + 1;
    pub const PropertyCallbackInfo_Boolean_Enum_kHolderIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kCallbackInfoIndex + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    ///
    pub const PropertyCallbackInfo_Boolean_Enum_kFirstOptionalArgument: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kHolderIndex + 1;
    pub const PropertyCallbackInfo_Boolean_Enum_kShouldThrowOnErrorIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kFirstOptionalArgument;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const PropertyCallbackInfo_Boolean_Enum_kValueIndex: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kShouldThrowOnErrorIndex + 1;
    pub const PropertyCallbackInfo_Boolean_Enum_kFullArgsLength: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kValueIndex + 1;
    pub const PropertyCallbackInfo_Boolean_Enum_kMandatoryArgsLength: PropertyCallbackInfo_Boolean_Enum =
        Self::PropertyCallbackInfo_Boolean_Enum_kFirstOptionalArgument;
    pub const PropertyCallbackInfo_Boolean_Enum_kOptionalArgsLength: PropertyCallbackInfo_Boolean_Enum =
        (Self::PropertyCallbackInfo_Boolean_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Boolean_Enum_kFirstOptionalArgument as i32) as u32;
    /// Various lengths of just Api arguments part.
    pub const PropertyCallbackInfo_Boolean_Enum_kMandatoryApiArgsLength: PropertyCallbackInfo_Boolean_Enum =
        (Self::PropertyCallbackInfo_Boolean_Enum_kMandatoryArgsLength as i32
            - Self::PropertyCallbackInfo_Boolean_Enum_kFirstApiArgumentIndex as i32) as u32;
    pub const PropertyCallbackInfo_Boolean_Enum_kFullApiArgsLength: PropertyCallbackInfo_Boolean_Enum =
        (Self::PropertyCallbackInfo_Boolean_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Boolean_Enum_kFirstApiArgumentIndex as i32) as u32;
}

pub type PropertyCallbackInfo_Integer_Enum = u32;
impl PropertyCallbackInfo<Integer> {
    /// Frame arguments block.
    pub const PropertyCallbackInfo_Integer_Enum_kPropertyKeyIndex: PropertyCallbackInfo_Integer_Enum = 0;
    /// Regular ExitFrame structure.
    pub const PropertyCallbackInfo_Integer_Enum_kFrameSPIndex: PropertyCallbackInfo_Integer_Enum = 1;
    pub const PropertyCallbackInfo_Integer_Enum_kFrameTypeIndex: PropertyCallbackInfo_Integer_Enum = 2;
    /// Optional, see I::kFrameCPSlotCount.
    pub const PropertyCallbackInfo_Integer_Enum_kFrameConstantPoolIndex: PropertyCallbackInfo_Integer_Enum = 3;
    pub const PropertyCallbackInfo_Integer_Enum_kFrameFPIndex: PropertyCallbackInfo_Integer_Enum =
        (Self::PropertyCallbackInfo_Integer_Enum_kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const PropertyCallbackInfo_Integer_Enum_kFramePCIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kFrameFPIndex + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const PropertyCallbackInfo_Integer_Enum_kFirstApiArgumentIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kFramePCIndex + 1;
    pub const PropertyCallbackInfo_Integer_Enum_kIsolateIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kFirstApiArgumentIndex;
    pub const PropertyCallbackInfo_Integer_Enum_kReturnValueIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kIsolateIndex + 1;
    pub const PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kReturnValueIndex + 1;
    pub const PropertyCallbackInfo_Integer_Enum_kHolderIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kCallbackInfoIndex + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    ///
    pub const PropertyCallbackInfo_Integer_Enum_kFirstOptionalArgument: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kHolderIndex + 1;
    pub const PropertyCallbackInfo_Integer_Enum_kShouldThrowOnErrorIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kFirstOptionalArgument;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const PropertyCallbackInfo_Integer_Enum_kValueIndex: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kShouldThrowOnErrorIndex + 1;
    pub const PropertyCallbackInfo_Integer_Enum_kFullArgsLength: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kValueIndex + 1;
    pub const PropertyCallbackInfo_Integer_Enum_kMandatoryArgsLength: PropertyCallbackInfo_Integer_Enum =
        Self::PropertyCallbackInfo_Integer_Enum_kFirstOptionalArgument;
    pub const PropertyCallbackInfo_Integer_Enum_kOptionalArgsLength: PropertyCallbackInfo_Integer_Enum =
        (Self::PropertyCallbackInfo_Integer_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Integer_Enum_kFirstOptionalArgument as i32) as u32;
    /// Various lengths of just Api arguments part.
    pub const PropertyCallbackInfo_Integer_Enum_kMandatoryApiArgsLength: PropertyCallbackInfo_Integer_Enum =
        (Self::PropertyCallbackInfo_Integer_Enum_kMandatoryArgsLength as i32
            - Self::PropertyCallbackInfo_Integer_Enum_kFirstApiArgumentIndex as i32) as u32;
    pub const PropertyCallbackInfo_Integer_Enum_kFullApiArgsLength: PropertyCallbackInfo_Integer_Enum =
        (Self::PropertyCallbackInfo_Integer_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Integer_Enum_kFirstApiArgumentIndex as i32) as u32;
}

pub type PropertyCallbackInfo_Value_Enum = u32;
impl PropertyCallbackInfo<Value> {
    /// Frame arguments block.
    pub const PropertyCallbackInfo_Value_Enum_kPropertyKeyIndex: PropertyCallbackInfo_Value_Enum = 0;
    /// Regular ExitFrame structure.
    pub const PropertyCallbackInfo_Value_Enum_kFrameSPIndex: PropertyCallbackInfo_Value_Enum = 1;
    pub const PropertyCallbackInfo_Value_Enum_kFrameTypeIndex: PropertyCallbackInfo_Value_Enum = 2;
    /// Optional, see I::kFrameCPSlotCount.
    pub const PropertyCallbackInfo_Value_Enum_kFrameConstantPoolIndex: PropertyCallbackInfo_Value_Enum = 3;
    pub const PropertyCallbackInfo_Value_Enum_kFrameFPIndex: PropertyCallbackInfo_Value_Enum =
        (Self::PropertyCallbackInfo_Value_Enum_kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const PropertyCallbackInfo_Value_Enum_kFramePCIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kFrameFPIndex + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const PropertyCallbackInfo_Value_Enum_kFirstApiArgumentIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kFramePCIndex + 1;
    pub const PropertyCallbackInfo_Value_Enum_kIsolateIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kFirstApiArgumentIndex;
    pub const PropertyCallbackInfo_Value_Enum_kReturnValueIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kIsolateIndex + 1;
    pub const PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kReturnValueIndex + 1;
    pub const PropertyCallbackInfo_Value_Enum_kHolderIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    ///
    pub const PropertyCallbackInfo_Value_Enum_kFirstOptionalArgument: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kHolderIndex + 1;
    pub const PropertyCallbackInfo_Value_Enum_kShouldThrowOnErrorIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kFirstOptionalArgument;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const PropertyCallbackInfo_Value_Enum_kValueIndex: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kShouldThrowOnErrorIndex + 1;
    pub const PropertyCallbackInfo_Value_Enum_kFullArgsLength: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kValueIndex + 1;
    pub const PropertyCallbackInfo_Value_Enum_kMandatoryArgsLength: PropertyCallbackInfo_Value_Enum =
        Self::PropertyCallbackInfo_Value_Enum_kFirstOptionalArgument;
    pub const PropertyCallbackInfo_Value_Enum_kOptionalArgsLength: PropertyCallbackInfo_Value_Enum =
        (Self::PropertyCallbackInfo_Value_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Value_Enum_kFirstOptionalArgument as i32) as u32;
    /// Various lengths of just Api arguments part.
    pub const PropertyCallbackInfo_Value_Enum_kMandatoryApiArgsLength: PropertyCallbackInfo_Value_Enum =
        (Self::PropertyCallbackInfo_Value_Enum_kMandatoryArgsLength as i32
            - Self::PropertyCallbackInfo_Value_Enum_kFirstApiArgumentIndex as i32) as u32;
    pub const PropertyCallbackInfo_Value_Enum_kFullApiArgsLength: PropertyCallbackInfo_Value_Enum =
        (Self::PropertyCallbackInfo_Value_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_Value_Enum_kFirstApiArgumentIndex as i32) as u32;
}

pub type PropertyCallbackInfo_void_Enum = u32;
impl PropertyCallbackInfo<()> {
    /// Frame arguments block.
    pub const PropertyCallbackInfo_void_Enum_kPropertyKeyIndex: PropertyCallbackInfo_void_Enum = 0;
    /// Regular ExitFrame structure.
    pub const PropertyCallbackInfo_void_Enum_kFrameSPIndex: PropertyCallbackInfo_void_Enum = 1;
    pub const PropertyCallbackInfo_void_Enum_kFrameTypeIndex: PropertyCallbackInfo_void_Enum = 2;
    /// Optional, see I::kFrameCPSlotCount.
    pub const PropertyCallbackInfo_void_Enum_kFrameConstantPoolIndex: PropertyCallbackInfo_void_Enum = 3;
    pub const PropertyCallbackInfo_void_Enum_kFrameFPIndex: PropertyCallbackInfo_void_Enum =
        (Self::PropertyCallbackInfo_void_Enum_kFrameConstantPoolIndex as i32 + Internals::kFrameCPSlotCount) as u32;
    pub const PropertyCallbackInfo_void_Enum_kFramePCIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kFrameFPIndex + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const PropertyCallbackInfo_void_Enum_kFirstApiArgumentIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kFramePCIndex + 1;
    pub const PropertyCallbackInfo_void_Enum_kIsolateIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kFirstApiArgumentIndex;
    pub const PropertyCallbackInfo_void_Enum_kReturnValueIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kIsolateIndex + 1;
    pub const PropertyCallbackInfo_void_Enum_kCallbackInfoIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kReturnValueIndex + 1;
    pub const PropertyCallbackInfo_void_Enum_kHolderIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kCallbackInfoIndex + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    ///
    pub const PropertyCallbackInfo_void_Enum_kFirstOptionalArgument: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kHolderIndex + 1;
    pub const PropertyCallbackInfo_void_Enum_kShouldThrowOnErrorIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kFirstOptionalArgument;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const PropertyCallbackInfo_void_Enum_kValueIndex: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kShouldThrowOnErrorIndex + 1;
    pub const PropertyCallbackInfo_void_Enum_kFullArgsLength: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kValueIndex + 1;
    pub const PropertyCallbackInfo_void_Enum_kMandatoryArgsLength: PropertyCallbackInfo_void_Enum =
        Self::PropertyCallbackInfo_void_Enum_kFirstOptionalArgument;
    pub const PropertyCallbackInfo_void_Enum_kOptionalArgsLength: PropertyCallbackInfo_void_Enum =
        (Self::PropertyCallbackInfo_void_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_void_Enum_kFirstOptionalArgument as i32) as u32;
    /// Various lengths of just Api arguments part.
    pub const PropertyCallbackInfo_void_Enum_kMandatoryApiArgsLength: PropertyCallbackInfo_void_Enum =
        (Self::PropertyCallbackInfo_void_Enum_kMandatoryArgsLength as i32
            - Self::PropertyCallbackInfo_void_Enum_kFirstApiArgumentIndex as i32) as u32;
    pub const PropertyCallbackInfo_void_Enum_kFullApiArgsLength: PropertyCallbackInfo_void_Enum =
        (Self::PropertyCallbackInfo_void_Enum_kFullArgsLength as i32
            - Self::PropertyCallbackInfo_void_Enum_kFirstApiArgumentIndex as i32) as u32;
}

impl<T: Copy> ReturnValue<T> {
    // --- Implementation ---

    #[inline(always)]
    pub unsafe fn new(slot: *mut usize) -> Self { Self { value_: slot, _of: std::marker::PhantomData } }

    #[inline(always)]
    pub unsafe fn SetInternal(this: *mut Self, value: usize) {
        // Ensure that the upper 32-bits are not modified. Compiler should be
        // able to optimize this to a store of a lower 32-bits of the value.
        // This is fine since the callback can return only JavaScript values which
        // are either Smis or heap objects allocated in the main cage.
        *(*this).value_ = Internals::DecompressTaggedField(*(*this).value_, Internals::CompressTagged(value));
    }

    #[inline(always)]
    pub unsafe fn Set_T<S: Copy>(this: *mut Self, handle: Local<S>) {
        if handle.base.base.IsEmpty() {
            Self::v8_SetDefaultValue_23ee5(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn SetNonEmpty<S: Copy>(this: *mut Self, handle: Local<S>) {
        Self::SetInternal(this, handle.base.base.ptr());
    }

    #[inline(always)]
    pub unsafe fn Set_i32(this: *mut Self, i: i32) {
        let result = Internals::TryIntegralToSmi_i32(i);
        if result.__Cr_to_bool_const_b2e93() {
            Self::SetInternal(this, *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(&raw const result));
            return;
        }
        Self::SetNonEmpty::<Integer>(this, Integer::New((*this).GetIsolate(), i));
    }

    /// Fast primitive number setters.
    #[inline(always)]
    pub unsafe fn Set_bool(this: *mut Self, value: bool) {
        Self::SetInternal(
            this,
            if value { crate::static_roots::TrueValue } else { crate::static_roots::FalseValue } as usize,
        );
    }

    /// Default value depends on <T>:
    ///  - <void> -> true_value,
    ///  - <v8::Boolean> -> true_value,
    ///  - <v8::Integer> -> 0,
    ///  - <v8::Value> -> undefined_value,
    ///  - <v8::Array> -> undefined_value.
    #[inline(always)]
    pub unsafe fn v8_SetDefaultValue_23ee5(this: *mut Self) {
        Self::SetInternal(this, crate::static_roots::UndefinedValue as usize);
    }

    /// Convenience getter for the Isolate.
    #[inline(always)]
    pub unsafe fn GetIsolate(self) -> *mut Isolate {
        *(self.value_.offset(kIsolateValueIndex as isize) as *mut *mut Isolate)
    }

    /// Getter. Creates a new Local<> so it comes with a certain performance
    /// hit. If the ReturnValue was not yet set, this will return the undefined
    /// value.
    #[inline(always)]
    pub unsafe fn Get(self) -> Local<Value> {
        Local::<Value>::v8_New_Isolate_ptr_T_59e63(self.GetIsolate(), ValueHelper::SlotAsValue::<Value>(self.value_))
    }
}

impl ReturnValue<Value> {
    /// Handle-based setters.
    #[inline(always)]
    pub unsafe fn Set_Value(this: *mut Self, handle: *const Global<Value>) {
        if (*handle).base.base.IsEmpty() {
            Self::v8_SetDefaultValue_23ee5(this);
        } else {
            Self::SetInternal(this, (*handle).base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn Set(this: *mut Self, i: f64) {
        Self::SetNonEmpty::<Number>(this, Number::New((*this).GetIsolate(), i));
    }

    #[inline(always)]
    pub unsafe fn Set_isize(this: *mut Self, i: isize) {
        let result = Internals::TryIntegralToSmi_isize(i);
        if result.__Cr_to_bool_const_b2e93() {
            Self::SetInternal(this, *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(&raw const result));
            return;
        }
        Self::SetNonEmpty::<Number>(this, Number::New((*this).GetIsolate(), i as f64));
    }

    #[inline(always)]
    pub unsafe fn Set_u32(this: *mut Self, i: u32) {
        let result = Internals::TryIntegralToSmi_u32(i);
        if result.__Cr_to_bool_const_b2e93() {
            Self::SetInternal(this, *__Cr_optional_15d95::<usize>::__Cr_op_deref_const_d5249(&raw const result));
            return;
        }
        Self::SetNonEmpty::<Integer>(this, Integer::NewFromUnsigned((*this).GetIsolate(), i));
    }

    /// Fast JS primitive setters.
    #[inline(always)]
    pub unsafe fn SetNull(this: *mut Self) { Self::SetInternal(this, crate::static_roots::NullValue as usize); }

    #[inline(always)]
    pub unsafe fn SetUndefined(this: *mut Self) {
        Self::SetInternal(this, crate::static_roots::UndefinedValue as usize);
    }
}

impl ReturnValue<Integer> {
    #[inline(always)]
    pub unsafe fn Set_Integer(this: *mut Self, handle: Local<Integer>) {
        if handle.base.base.IsEmpty() {
            Self::v8_SetDefaultValue_4551c(this);
        } else {
            Self::SetInternal(this, handle.base.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn v8_SetDefaultValue_4551c(this: *mut Self) {
        Self::SetInternal(this, Internals::IntegralToSmi_i32(0));
    }
}

impl<F: Copy> FunctionCallbackInfo<F> {
    /// *
    /// Accessor for the available arguments. Returns `undefined` if the index
    /// is out of bounds.
    #[inline(always)]
    pub unsafe fn op_index<const N: i32, const M: i32>(this: *const Self, i: i32) -> Local<Value> {
        if i < 0 || Self::Length(this) <= i {
            return Local::<Value>::new_T_373::<Primitive>(Undefined(Self::GetIsolate::<M>(this)));
        }
        Local::<Value>::FromSlot(
            (&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(N.wrapping_add(i) as isize),
        )
    }

    /// * Returns the receiver. This corresponds to the "this" value.
    #[inline(always)]
    pub unsafe fn This<const N: i32>(this: *const Self) -> Local<Object> {
        Local::<Object>::FromSlot((&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(N as isize))
    }

    /// * The data argument specified when creating the callback as `v8::Data`.
    #[inline(always)]
    pub unsafe fn DataV2<const N: i32, const M: i32>(this: *const Self) -> Local<Data> {
        let target =
            Local::<Data>::FromSlot((&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(N as isize));
        GetFunctionTemplateDataV2(Self::GetIsolate::<M>(this), target)
    }

    /// * The current Isolate.
    #[inline(always)]
    pub unsafe fn GetIsolate<const N: i32>(this: *const Self) -> *mut Isolate {
        *(&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(N as isize) as *mut Isolate
    }

    /// * The ReturnValue for the call.
    #[inline(always)]
    pub unsafe fn GetReturnValue<const N: i32>(this: *const Self) -> ReturnValue<F> {
        ReturnValue::<F>::new((&raw mut (*(this as *mut Self)).values_ as *mut usize).offset(N as isize))
    }

    /// * The number of available arguments.
    #[inline(always)]
    pub unsafe fn Length(this: *const Self) -> i32 { (*(this as *mut Self)).values_[0] as i32 }
}

impl<T: Copy> PropertyCallbackInfo<T> {
    /// Indicates whether this is a named accessor/interceptor callback call
    /// or an indexed one.
    #[inline(always)]
    pub unsafe fn IsNamed<const N: u32>(this: *const Self) -> bool {
        Internals::SmiValue(*(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(N as isize))
            == Internals::kFrameTypeApiNamedAccessorExit
    }

    /// *
    /// \return The isolate of the property access.
    #[inline(always)]
    pub unsafe fn GetIsolate<const N: u32>(this: *const Self) -> *mut Isolate {
        *((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(N as isize) as *mut *mut Isolate)
    }

    /// *
    /// \return The data set in the callback configuration as `v8::Data`.
    #[inline(always)]
    pub unsafe fn DataV2<const N: u32, const M: u32>(this: *const Self) -> Local<Data> {
        let callback_info = *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(N as isize);
        let data = Internals::ReadTaggedPointerField(callback_info, Internals::kCallbackInfoDataOffset);
        Local::<Data>::New_usize(Self::GetIsolate::<M>(this), data)
    }

    /// *
    /// \return The object in the prototype chain of the receiver that has the
    /// interceptor. Suppose you have `x` and its prototype is `y`, and `y`
    /// has an interceptor. Then `info.This()` is `x` and `info.Holder()` is `y`.
    /// In case the property is installed on the global object the Holder()
    /// would return the global proxy.
    #[inline(always)]
    pub unsafe fn Holder<const N: u32>(this: *const Self) -> Local<Object> {
        Local::<Object>::FromSlot((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(N as isize))
    }

    /// *
    /// \return The return value of the callback.
    /// Can be changed by calling Set().
    /// \code
    /// info.GetReturnValue().Set(...)
    /// \endcode
    ///
    #[inline(always)]
    pub unsafe fn GetReturnValue<const N: u32>(this: *const Self) -> ReturnValue<T> {
        ReturnValue::<T>::new((&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(N as isize))
    }

    /// *
    /// For [[Set]], [[DefineOwnProperty]] and [[Delete]] operations (i.e.
    /// for setter/definer/deleter callbacks) indicates whether TypeError
    /// should be thrown upon operation failure. The callback should throw
    /// TypeError only if it's necessary to provide more details than a default
    /// error thrown by V8 contains in this case.
    ///
    /// \return True if the intercepted function should throw if an error occurs.
    /// Usually, `true` corresponds to `'use strict'` execution mode.
    ///
    /// \note Always `false` when the operation was initiated by respecive
    /// `Reflect` call (i.e. `Reflect.set()`, `Reflect.defineProperty()` and
    /// `Reflect.deleteProperty()`).
    #[inline(always)]
    pub unsafe fn v8_ShouldThrowOnError_const_4b0c5(this: *const Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn v8_ShouldThrowOnError_const_7bdd9<const N: u32, const M: u32>(this: *const Self) -> bool {
        if *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(N as isize)
            != Internals::IntegralToSmi_i32(Internals::kInferShouldThrowMode)
        {
            return *(&raw mut (*(this as *mut Self)).args_ as *mut usize).offset(N as isize)
                != Internals::IntegralToSmi_i32(Internals::kDontThrow);
        }
        ShouldThrowOnError(Self::GetIsolate::<M>(this) as *mut crate::src::execution::isolate::Isolate)
    }
}
