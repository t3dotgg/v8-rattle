// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h

use std::marker::PhantomData;
use crate::include::v8_container::Array;
use crate::include::v8_data::Data;
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::Object;
use crate::include::v8_persistent_handle::Global;
use crate::include::v8_primitive::{Boolean, Integer, Number, undefined};
use crate::include::v8_value::Value;
use crate::src::api::api;
use crate::src::api::api::{
    DataV2, GetReturnValue, GetReturnValue_2, Holder, Index, Length, This, get_function_template_data_v2,
    should_throw_on_error,
};
use crate::test_::cctest::test_api::Set;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnValue<T> {
    pub value: Ptr<usize>,
    pub _of: PhantomData<T>,
}

/// See FunctionCallbackInfo.
pub const ISOLATE_VALUE_INDEX: i32 = -1;

#[cfg(not(feature = "libv8.so"))]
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
    pub values: [usize; 1],
    pub _of: PhantomData<F>,
}

/// Frame block, matches the layout of ApiCallbackExitFrame.
/// See ApiCallbackExitFrameConstants.
pub type FunctionCallbackInfoEnumValue = i32;
impl FunctionCallbackInfo<Value> {
    //
    // Optional frame arguments block (exists only for API_CONSTRUCT_EXIT
    // frame).

    /// Frame arguments block.
    pub const NEW_TARGET_INDEX: FunctionCallbackInfoEnumValue = -1;
    //
    // Mandatory part, exists for both API_CALLBACK_EXIT and API_CONSTRUCT_EXIT
    // frames.

    /// Frame arguments block.
    pub const ARGC_INDEX: FunctionCallbackInfoEnumValue = 0;
    /// Regular ExitFrame structure.
    pub const FRAME_SP_INDEX: FunctionCallbackInfoEnumValue = 1;
    pub const FRAME_TYPE_INDEX: FunctionCallbackInfoEnumValue = 2;
    /// Optional, see I::FRAME_CP_SLOT_COUNT.
    pub const FRAME_CONSTANT_POOL_INDEX: FunctionCallbackInfoEnumValue = 3;
    pub const FRAME_FP_INDEX: FunctionCallbackInfoEnumValue =
        Self::FRAME_CONSTANT_POOL_INDEX + Internals::FRAME_CP_SLOT_COUNT;
    pub const FRAME_PC_INDEX: FunctionCallbackInfoEnumValue = Self::FRAME_FP_INDEX + 1;
    /// Api arguments block, starts at kFirstArgumentIndex.
    pub const FIRST_API_ARGUMENT_INDEX: FunctionCallbackInfoEnumValue = Self::FRAME_PC_INDEX + 1;
    pub const ISOLATE_INDEX: FunctionCallbackInfoEnumValue = Self::FIRST_API_ARGUMENT_INDEX;
    pub const RETURN_VALUE_INDEX: FunctionCallbackInfoEnumValue = Self::ISOLATE_INDEX + 1;
    pub const CONTEXT_INDEX: FunctionCallbackInfoEnumValue = Self::RETURN_VALUE_INDEX + 1;
    pub const TARGET_INDEX: FunctionCallbackInfoEnumValue = Self::CONTEXT_INDEX + 1;
    /// JS args block, starts at kFrameFirstImplicitArgsIndex.
    pub const RECEIVER_INDEX: FunctionCallbackInfoEnumValue = Self::TARGET_INDEX + 1;
    pub const FIRST_JS_ARGUMENT_INDEX: FunctionCallbackInfoEnumValue = Self::RECEIVER_INDEX + 1;
    /// Mandatory part includes receiver.
    pub const ARGS_LENGTH: FunctionCallbackInfoEnumValue = Self::RECEIVER_INDEX + 1;
    /// Optional part size (exists only for API_CONSTRUCT_EXIT frame).
    pub const OPTIONAL_ARGS_LENGTH: FunctionCallbackInfoEnumValue = 1;
    /// The length of just Api arguments part.
    pub const API_ARGS_LENGTH: FunctionCallbackInfoEnumValue = Self::RECEIVER_INDEX - Self::FIRST_API_ARGUMENT_INDEX;
}

pub type FunctionCallbackInfoEnumVoid = i32;
impl FunctionCallbackInfo<()> {
    //
    // Optional frame arguments block (exists only for API_CONSTRUCT_EXIT
    // frame).

    /// Frame arguments block.
    pub const NEW_TARGET_INDEX: FunctionCallbackInfoEnumVoid = -1;
    //
    // Mandatory part, exists for both API_CALLBACK_EXIT and API_CONSTRUCT_EXIT
    // frames.

    /// Frame arguments block.
    pub const ARGC_INDEX: FunctionCallbackInfoEnumVoid = 0;
    /// Regular ExitFrame structure.
    pub const FRAME_SP_INDEX: FunctionCallbackInfoEnumVoid = 1;
    pub const FRAME_TYPE_INDEX: FunctionCallbackInfoEnumVoid = 2;
    /// Optional, see I::FRAME_CP_SLOT_COUNT.
    pub const FRAME_CONSTANT_POOL_INDEX: FunctionCallbackInfoEnumVoid = 3;
    pub const FRAME_FP_INDEX: FunctionCallbackInfoEnumVoid =
        Self::FRAME_CONSTANT_POOL_INDEX + Internals::FRAME_CP_SLOT_COUNT;
    pub const FRAME_PC_INDEX: FunctionCallbackInfoEnumVoid = Self::FRAME_FP_INDEX + 1;
    /// Api arguments block, starts at kFirstArgumentIndex.
    pub const FIRST_API_ARGUMENT_INDEX: FunctionCallbackInfoEnumVoid = Self::FRAME_PC_INDEX + 1;
    pub const ISOLATE_INDEX: FunctionCallbackInfoEnumVoid = Self::FIRST_API_ARGUMENT_INDEX;
    pub const RETURN_VALUE_INDEX: FunctionCallbackInfoEnumVoid = Self::ISOLATE_INDEX + 1;
    pub const CONTEXT_INDEX: FunctionCallbackInfoEnumVoid = Self::RETURN_VALUE_INDEX + 1;
    pub const TARGET_INDEX: FunctionCallbackInfoEnumVoid = Self::CONTEXT_INDEX + 1;
    /// JS args block, starts at kFrameFirstImplicitArgsIndex.
    pub const RECEIVER_INDEX: FunctionCallbackInfoEnumVoid = Self::TARGET_INDEX + 1;
    pub const FIRST_JS_ARGUMENT_INDEX: FunctionCallbackInfoEnumVoid = Self::RECEIVER_INDEX + 1;
    /// Mandatory part includes receiver.
    pub const ARGS_LENGTH: FunctionCallbackInfoEnumVoid = Self::RECEIVER_INDEX + 1;
    /// Optional part size (exists only for API_CONSTRUCT_EXIT frame).
    pub const OPTIONAL_ARGS_LENGTH: FunctionCallbackInfoEnumVoid = 1;
    /// The length of just Api arguments part.
    pub const API_ARGS_LENGTH: FunctionCallbackInfoEnumVoid = Self::RECEIVER_INDEX - Self::FIRST_API_ARGUMENT_INDEX;
}

impl FunctionCallbackInfo<Value> {
    #[inline]
    pub unsafe fn address_of_first_argument(&self) -> Ptr<usize> {
        self.values.p().cast::<usize>().offset(Self::FIRST_JS_ARGUMENT_INDEX as isize)
    }

    /// Accessor for the available arguments. Returns `undefined` if the index
    /// is out of bounds.
    #[inline(always)]
    pub unsafe fn index(&self, i: i32) -> Local<Value> {
        if i < 0 || self.length() <= i {
            return Local::from_local_primitive(undefined(self.get_isolate()));
        }
        Local::from_slot(self.values.p().cast::<usize>().offset(Self::FIRST_JS_ARGUMENT_INDEX.wrapping_add(i) as isize))
    }

    /// Returns the receiver. This corresponds to the "this" value.
    #[inline(always)]
    pub unsafe fn this_(&self) -> Local<Object> {
        Local::from_slot(self.values.p().cast::<usize>().offset(Self::RECEIVER_INDEX as isize))
    }

    /// The data argument specified when creating the callback as `v8::Data`.
    #[inline(always)]
    pub unsafe fn data_v2(&self) -> Local<Data> {
        let target = Local::<Data>::from_slot(self.values.p().cast::<usize>().offset(Self::TARGET_INDEX as isize));
        get_function_template_data_v2(self.get_isolate(), target)
    }

    /// The current Isolate.
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> {
        Ptr::new(*self.values.p().cast::<usize>().offset(Self::ISOLATE_INDEX as isize) as *mut Isolate)
    }

    /// The ReturnValue for the call.
    #[inline(always)]
    pub unsafe fn get_return_value(&self) -> ReturnValue<Value> {
        ReturnValue::new(self.values.p().cast::<usize>().offset(Self::RETURN_VALUE_INDEX as isize))
    }

    /// Indicates whether this is a regular call or a construct call.
    #[inline(always)]
    pub unsafe fn is_construct_call(&self) -> bool {
        Internals::smi_value(*self.values.p().cast::<usize>().offset(Self::FRAME_TYPE_INDEX as isize))
            == Internals::FRAME_TYPE_API_CONSTRUCT_EXIT
    }

    /// The number of available arguments.
    #[inline(always)]
    pub unsafe fn length(&self) -> i32 { self.values[Self::ARGC_INDEX as usize] as i32 }
}

/// The information passed to a property callback about the context
/// of the property access.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyCallbackInfo<T> {
    /// Declare as mutable to let GC modify the contents of the slots even though
    /// it's not possible to change values via this class.
    /// Define the array size as 1 to make it clear that we are going to access
    /// it out-of-bounds anyway.
    pub args: [usize; 1],
    pub _of: PhantomData<T>,
}

/// Frame block, matches the layout of ApiAccessorExitFrame.
/// See ApiAccessorExitFrameConstants.
pub type PropertyCallbackInfoEnumArray = u32;
impl PropertyCallbackInfo<Array> {
    /// Frame arguments block.
    pub const PROPERTY_KEY_INDEX: PropertyCallbackInfoEnumArray = 0;
    /// Regular ExitFrame structure.
    pub const FRAME_SP_INDEX: PropertyCallbackInfoEnumArray = 1;
    pub const FRAME_TYPE_INDEX: PropertyCallbackInfoEnumArray = 2;
    /// Optional, see I::FRAME_CP_SLOT_COUNT.
    pub const FRAME_CONSTANT_POOL_INDEX: PropertyCallbackInfoEnumArray = 3;
    pub const FRAME_FP_INDEX: PropertyCallbackInfoEnumArray =
        Self::FRAME_CONSTANT_POOL_INDEX.wrapping_add(Internals::FRAME_CP_SLOT_COUNT as u32);
    pub const FRAME_PC_INDEX: PropertyCallbackInfoEnumArray = Self::FRAME_FP_INDEX + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const FIRST_API_ARGUMENT_INDEX: PropertyCallbackInfoEnumArray = Self::FRAME_PC_INDEX + 1;
    pub const ISOLATE_INDEX: PropertyCallbackInfoEnumArray = Self::FIRST_API_ARGUMENT_INDEX;
    pub const RETURN_VALUE_INDEX: PropertyCallbackInfoEnumArray = Self::ISOLATE_INDEX + 1;
    pub const CALLBACK_INFO_INDEX: PropertyCallbackInfoEnumArray = Self::RETURN_VALUE_INDEX + 1;
    pub const HOLDER_INDEX: PropertyCallbackInfoEnumArray = Self::CALLBACK_INFO_INDEX + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    pub const FIRST_OPTIONAL_ARGUMENT: PropertyCallbackInfoEnumArray = Self::HOLDER_INDEX + 1;
    pub const SHOULD_THROW_ON_ERROR_INDEX: PropertyCallbackInfoEnumArray = Self::FIRST_OPTIONAL_ARGUMENT;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const VALUE_INDEX: PropertyCallbackInfoEnumArray = Self::SHOULD_THROW_ON_ERROR_INDEX + 1;
    pub const FULL_ARGS_LENGTH: PropertyCallbackInfoEnumArray = Self::VALUE_INDEX + 1;
    pub const MANDATORY_ARGS_LENGTH: PropertyCallbackInfoEnumArray = Self::FIRST_OPTIONAL_ARGUMENT;
    pub const OPTIONAL_ARGS_LENGTH: PropertyCallbackInfoEnumArray =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_OPTIONAL_ARGUMENT);
    /// Various lengths of just Api arguments part.
    pub const MANDATORY_API_ARGS_LENGTH: PropertyCallbackInfoEnumArray =
        Self::MANDATORY_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
    pub const FULL_API_ARGS_LENGTH: PropertyCallbackInfoEnumArray =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
}

pub type PropertyCallbackInfoEnumBoolean = u32;
impl PropertyCallbackInfo<Boolean> {
    /// Frame arguments block.
    pub const PROPERTY_KEY_INDEX: PropertyCallbackInfoEnumBoolean = 0;
    /// Regular ExitFrame structure.
    pub const FRAME_SP_INDEX: PropertyCallbackInfoEnumBoolean = 1;
    pub const FRAME_TYPE_INDEX: PropertyCallbackInfoEnumBoolean = 2;
    /// Optional, see I::FRAME_CP_SLOT_COUNT.
    pub const FRAME_CONSTANT_POOL_INDEX: PropertyCallbackInfoEnumBoolean = 3;
    pub const FRAME_FP_INDEX: PropertyCallbackInfoEnumBoolean =
        Self::FRAME_CONSTANT_POOL_INDEX.wrapping_add(Internals::FRAME_CP_SLOT_COUNT as u32);
    pub const FRAME_PC_INDEX: PropertyCallbackInfoEnumBoolean = Self::FRAME_FP_INDEX + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const FIRST_API_ARGUMENT_INDEX: PropertyCallbackInfoEnumBoolean = Self::FRAME_PC_INDEX + 1;
    pub const ISOLATE_INDEX: PropertyCallbackInfoEnumBoolean = Self::FIRST_API_ARGUMENT_INDEX;
    pub const RETURN_VALUE_INDEX: PropertyCallbackInfoEnumBoolean = Self::ISOLATE_INDEX + 1;
    pub const CALLBACK_INFO_INDEX: PropertyCallbackInfoEnumBoolean = Self::RETURN_VALUE_INDEX + 1;
    pub const HOLDER_INDEX: PropertyCallbackInfoEnumBoolean = Self::CALLBACK_INFO_INDEX + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    pub const FIRST_OPTIONAL_ARGUMENT: PropertyCallbackInfoEnumBoolean = Self::HOLDER_INDEX + 1;
    pub const SHOULD_THROW_ON_ERROR_INDEX: PropertyCallbackInfoEnumBoolean = Self::FIRST_OPTIONAL_ARGUMENT;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const VALUE_INDEX: PropertyCallbackInfoEnumBoolean = Self::SHOULD_THROW_ON_ERROR_INDEX + 1;
    pub const FULL_ARGS_LENGTH: PropertyCallbackInfoEnumBoolean = Self::VALUE_INDEX + 1;
    pub const MANDATORY_ARGS_LENGTH: PropertyCallbackInfoEnumBoolean = Self::FIRST_OPTIONAL_ARGUMENT;
    pub const OPTIONAL_ARGS_LENGTH: PropertyCallbackInfoEnumBoolean =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_OPTIONAL_ARGUMENT);
    /// Various lengths of just Api arguments part.
    pub const MANDATORY_API_ARGS_LENGTH: PropertyCallbackInfoEnumBoolean =
        Self::MANDATORY_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
    pub const FULL_API_ARGS_LENGTH: PropertyCallbackInfoEnumBoolean =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
}

pub type PropertyCallbackInfoEnumInteger = u32;
impl PropertyCallbackInfo<Integer> {
    /// Frame arguments block.
    pub const PROPERTY_KEY_INDEX: PropertyCallbackInfoEnumInteger = 0;
    /// Regular ExitFrame structure.
    pub const FRAME_SP_INDEX: PropertyCallbackInfoEnumInteger = 1;
    pub const FRAME_TYPE_INDEX: PropertyCallbackInfoEnumInteger = 2;
    /// Optional, see I::FRAME_CP_SLOT_COUNT.
    pub const FRAME_CONSTANT_POOL_INDEX: PropertyCallbackInfoEnumInteger = 3;
    pub const FRAME_FP_INDEX: PropertyCallbackInfoEnumInteger =
        Self::FRAME_CONSTANT_POOL_INDEX.wrapping_add(Internals::FRAME_CP_SLOT_COUNT as u32);
    pub const FRAME_PC_INDEX: PropertyCallbackInfoEnumInteger = Self::FRAME_FP_INDEX + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const FIRST_API_ARGUMENT_INDEX: PropertyCallbackInfoEnumInteger = Self::FRAME_PC_INDEX + 1;
    pub const ISOLATE_INDEX: PropertyCallbackInfoEnumInteger = Self::FIRST_API_ARGUMENT_INDEX;
    pub const RETURN_VALUE_INDEX: PropertyCallbackInfoEnumInteger = Self::ISOLATE_INDEX + 1;
    pub const CALLBACK_INFO_INDEX: PropertyCallbackInfoEnumInteger = Self::RETURN_VALUE_INDEX + 1;
    pub const HOLDER_INDEX: PropertyCallbackInfoEnumInteger = Self::CALLBACK_INFO_INDEX + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    pub const FIRST_OPTIONAL_ARGUMENT: PropertyCallbackInfoEnumInteger = Self::HOLDER_INDEX + 1;
    pub const SHOULD_THROW_ON_ERROR_INDEX: PropertyCallbackInfoEnumInteger = Self::FIRST_OPTIONAL_ARGUMENT;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const VALUE_INDEX: PropertyCallbackInfoEnumInteger = Self::SHOULD_THROW_ON_ERROR_INDEX + 1;
    pub const FULL_ARGS_LENGTH: PropertyCallbackInfoEnumInteger = Self::VALUE_INDEX + 1;
    pub const MANDATORY_ARGS_LENGTH: PropertyCallbackInfoEnumInteger = Self::FIRST_OPTIONAL_ARGUMENT;
    pub const OPTIONAL_ARGS_LENGTH: PropertyCallbackInfoEnumInteger =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_OPTIONAL_ARGUMENT);
    /// Various lengths of just Api arguments part.
    pub const MANDATORY_API_ARGS_LENGTH: PropertyCallbackInfoEnumInteger =
        Self::MANDATORY_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
    pub const FULL_API_ARGS_LENGTH: PropertyCallbackInfoEnumInteger =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
}

pub type PropertyCallbackInfoEnumValue = u32;
impl PropertyCallbackInfo<Value> {
    /// Frame arguments block.
    pub const PROPERTY_KEY_INDEX: PropertyCallbackInfoEnumValue = 0;
    /// Regular ExitFrame structure.
    pub const FRAME_SP_INDEX: PropertyCallbackInfoEnumValue = 1;
    pub const FRAME_TYPE_INDEX: PropertyCallbackInfoEnumValue = 2;
    /// Optional, see I::FRAME_CP_SLOT_COUNT.
    pub const FRAME_CONSTANT_POOL_INDEX: PropertyCallbackInfoEnumValue = 3;
    pub const FRAME_FP_INDEX: PropertyCallbackInfoEnumValue =
        Self::FRAME_CONSTANT_POOL_INDEX.wrapping_add(Internals::FRAME_CP_SLOT_COUNT as u32);
    pub const FRAME_PC_INDEX: PropertyCallbackInfoEnumValue = Self::FRAME_FP_INDEX + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const FIRST_API_ARGUMENT_INDEX: PropertyCallbackInfoEnumValue = Self::FRAME_PC_INDEX + 1;
    pub const ISOLATE_INDEX: PropertyCallbackInfoEnumValue = Self::FIRST_API_ARGUMENT_INDEX;
    pub const RETURN_VALUE_INDEX: PropertyCallbackInfoEnumValue = Self::ISOLATE_INDEX + 1;
    pub const CALLBACK_INFO_INDEX: PropertyCallbackInfoEnumValue = Self::RETURN_VALUE_INDEX + 1;
    pub const HOLDER_INDEX: PropertyCallbackInfoEnumValue = Self::CALLBACK_INFO_INDEX + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    pub const FIRST_OPTIONAL_ARGUMENT: PropertyCallbackInfoEnumValue = Self::HOLDER_INDEX + 1;
    pub const SHOULD_THROW_ON_ERROR_INDEX: PropertyCallbackInfoEnumValue = Self::FIRST_OPTIONAL_ARGUMENT;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const VALUE_INDEX: PropertyCallbackInfoEnumValue = Self::SHOULD_THROW_ON_ERROR_INDEX + 1;
    pub const FULL_ARGS_LENGTH: PropertyCallbackInfoEnumValue = Self::VALUE_INDEX + 1;
    pub const MANDATORY_ARGS_LENGTH: PropertyCallbackInfoEnumValue = Self::FIRST_OPTIONAL_ARGUMENT;
    pub const OPTIONAL_ARGS_LENGTH: PropertyCallbackInfoEnumValue =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_OPTIONAL_ARGUMENT);
    /// Various lengths of just Api arguments part.
    pub const MANDATORY_API_ARGS_LENGTH: PropertyCallbackInfoEnumValue =
        Self::MANDATORY_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
    pub const FULL_API_ARGS_LENGTH: PropertyCallbackInfoEnumValue =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
}

pub type PropertyCallbackInfoEnumVoid = u32;
impl PropertyCallbackInfo<()> {
    /// Frame arguments block.
    pub const PROPERTY_KEY_INDEX: PropertyCallbackInfoEnumVoid = 0;
    /// Regular ExitFrame structure.
    pub const FRAME_SP_INDEX: PropertyCallbackInfoEnumVoid = 1;
    pub const FRAME_TYPE_INDEX: PropertyCallbackInfoEnumVoid = 2;
    /// Optional, see I::FRAME_CP_SLOT_COUNT.
    pub const FRAME_CONSTANT_POOL_INDEX: PropertyCallbackInfoEnumVoid = 3;
    pub const FRAME_FP_INDEX: PropertyCallbackInfoEnumVoid =
        Self::FRAME_CONSTANT_POOL_INDEX.wrapping_add(Internals::FRAME_CP_SLOT_COUNT as u32);
    pub const FRAME_PC_INDEX: PropertyCallbackInfoEnumVoid = Self::FRAME_FP_INDEX + 1;
    /// Other arguments block, starts at kFirstArgumentIndex.
    pub const FIRST_API_ARGUMENT_INDEX: PropertyCallbackInfoEnumVoid = Self::FRAME_PC_INDEX + 1;
    pub const ISOLATE_INDEX: PropertyCallbackInfoEnumVoid = Self::FIRST_API_ARGUMENT_INDEX;
    pub const RETURN_VALUE_INDEX: PropertyCallbackInfoEnumVoid = Self::ISOLATE_INDEX + 1;
    pub const CALLBACK_INFO_INDEX: PropertyCallbackInfoEnumVoid = Self::RETURN_VALUE_INDEX + 1;
    pub const HOLDER_INDEX: PropertyCallbackInfoEnumVoid = Self::CALLBACK_INFO_INDEX + 1;
    ///
    /// Optional part, used only by setter/definer/deleter callbacks.
    pub const FIRST_OPTIONAL_ARGUMENT: PropertyCallbackInfoEnumVoid = Self::HOLDER_INDEX + 1;
    pub const SHOULD_THROW_ON_ERROR_INDEX: PropertyCallbackInfoEnumVoid = Self::FIRST_OPTIONAL_ARGUMENT;
    /// Used as value handle storage when called via CallApiSetter builtin.
    pub const VALUE_INDEX: PropertyCallbackInfoEnumVoid = Self::SHOULD_THROW_ON_ERROR_INDEX + 1;
    pub const FULL_ARGS_LENGTH: PropertyCallbackInfoEnumVoid = Self::VALUE_INDEX + 1;
    pub const MANDATORY_ARGS_LENGTH: PropertyCallbackInfoEnumVoid = Self::FIRST_OPTIONAL_ARGUMENT;
    pub const OPTIONAL_ARGS_LENGTH: PropertyCallbackInfoEnumVoid =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_OPTIONAL_ARGUMENT);
    /// Various lengths of just Api arguments part.
    pub const MANDATORY_API_ARGS_LENGTH: PropertyCallbackInfoEnumVoid =
        Self::MANDATORY_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
    pub const FULL_API_ARGS_LENGTH: PropertyCallbackInfoEnumVoid =
        Self::FULL_ARGS_LENGTH.wrapping_sub(Self::FIRST_API_ARGUMENT_INDEX);
}

impl<T: Copy> ReturnValue<T> {
    // --- Implementation ---

    #[inline(always)]
    pub unsafe fn new(slot: Ptr<usize>) -> Self { Self { value: slot, _of: PhantomData } }

    #[inline(always)]
    pub unsafe fn set_internal(&self, value: usize) {
        // Ensure that the upper 32-bits are not modified. Compiler should be
        // able to optimize this to a store of a lower 32-bits of the value.
        // This is fine since the callback can return only JavaScript values which
        // are either Smis or heap objects allocated in the main cage.
        *self.value.m() = Internals::decompress_tagged_field(*self.value, Internals::compress_tagged(value));
    }

    #[inline(always)]
    pub unsafe fn set_local<S: Copy>(&self, handle: Local<S>)
    where
        Self: SetDefaultValue,
    {
        if handle.base.is_empty() {
            <Self as SetDefaultValue>::set_default_value(self);
        } else {
            self.set_internal(handle.base.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn set_non_empty<S: Copy>(&self, handle: Local<S>) { self.set_internal(handle.base.ptr()); }

    #[inline(always)]
    pub unsafe fn set_i32(&self, i: i32) {
        let result = Internals::try_integral_to_smi_i32(i);
        if result.to_bool() {
            self.set_internal(*result.deref());
            return;
        }
        self.set_non_empty(Integer::make(self.get_isolate(), i));
    }

    /// Fast primitive number setters.
    #[inline(always)]
    pub unsafe fn set_bool(&self, value: bool) {
        self.set_internal(if value { crate::static_roots::TrueValue } else { crate::static_roots::FalseValue } as usize);
    }

    /// Default value depends on <T>:
    ///  - <void> -> true_value,
    ///  - <v8::Boolean> -> true_value,
    ///  - <v8::Integer> -> 0,
    ///  - <v8::Value> -> undefined_value,
    ///  - <v8::Array> -> undefined_value.
    #[inline(always)]
    pub unsafe fn set_default_value(&self) { self.set_internal(crate::static_roots::UndefinedValue as usize); }

    /// Convenience getter for the Isolate.
    #[inline(always)]
    pub unsafe fn get_isolate(self) -> Ptr<Isolate> {
        *self.value.offset(ISOLATE_VALUE_INDEX as isize).cast::<Ptr<Isolate>>()
    }

    /// Getter. Creates a new Local<> so it comes with a certain performance
    /// hit. If the ReturnValue was not yet set, this will return the undefined
    /// value.
    #[inline(always)]
    pub unsafe fn get(self) -> Local<Value> {
        Local::make_ptr(self.get_isolate(), ValueHelper::slot_as_value::<Value>(self.value))
    }
}

impl ReturnValue<Value> {
    /// Handle-based setters.
    #[inline(always)]
    pub unsafe fn set(&self, handle: Ptr<Global<Value>>) {
        if handle.is_empty() {
            self.set_default_value();
        } else {
            self.set_internal(handle.ptr());
        }
    }

    #[inline(always)]
    pub unsafe fn set_f64(&self, i: f64) { self.set_non_empty(Number::make_f64(self.get_isolate(), i)); }

    #[inline(always)]
    pub unsafe fn set_isize(&self, i: isize) {
        let result = Internals::try_integral_to_smi_isize(i);
        if result.to_bool() {
            self.set_internal(*result.deref());
            return;
        }
        self.set_non_empty(Number::make_f64(self.get_isolate(), i as f64));
    }

    #[inline(always)]
    pub unsafe fn set_u32(&self, i: u32) {
        let result = Internals::try_integral_to_smi_u32(i);
        if result.to_bool() {
            self.set_internal(*result.deref());
            return;
        }
        self.set_non_empty(Integer::new_from_unsigned(self.get_isolate(), i));
    }

    /// Fast JS primitive setters.
    #[inline(always)]
    pub unsafe fn set_null(&self) { self.set_internal(crate::static_roots::NullValue as usize); }

    #[inline(always)]
    pub unsafe fn set_undefined(&self) { self.set_internal(crate::static_roots::UndefinedValue as usize); }
}

pub trait SetDefaultValue: Sized {
    unsafe fn set_default_value(&self);
}

rt::forward!(ReturnValue<Value> as Set<f64>: set(&self, i: f64) = Self::set_f64);

impl<T: Copy> Set<i32> for ReturnValue<T> {
    #[inline(always)]
    unsafe fn set(&self, i: i32) { ReturnValue::<T>::set_i32(self, i) }
}

rt::forward!(ReturnValue<Value> as Set<isize>: set(&self, i: isize) = Self::set_isize);
rt::forward!(ReturnValue<Value> as Set<u32>: set(&self, i: u32) = Self::set_u32);

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> Set<bool> for ReturnValue<T> {
    #[inline(always)]
    unsafe fn set(&self, value: bool) { ReturnValue::<T>::set_bool(self, value) }
}

impl ReturnValue<Integer> {
    #[inline(always)]
    pub unsafe fn set_default_value_integer(&self) { self.set_internal(Internals::integral_to_smi_i32(0)); }
}

rt::forward!(ReturnValue<Array> as SetDefaultValue: set_default_value(&self) = Self::set_default_value);
rt::forward!(ReturnValue<Value> as SetDefaultValue: set_default_value(&self) = Self::set_default_value);
#[cfg(feature = "cctest")]
rt::forward!(ReturnValue<Boolean> as SetDefaultValue: set_default_value(&self) = Self::set_default_value_boolean);
rt::forward!(ReturnValue<Integer> as SetDefaultValue: set_default_value(&self) = Self::set_default_value_integer);

impl FunctionCallbackInfo<()> {
    #[inline(always)]
    pub unsafe fn index(&self, i: i32) -> Local<Value> {
        if i < 0 || self.length() <= i {
            return Local::from_local_primitive(undefined(self.get_isolate()));
        }
        Local::from_slot(self.values.p().cast::<usize>().offset(Self::FIRST_JS_ARGUMENT_INDEX.wrapping_add(i) as isize))
    }

    #[inline(always)]
    pub unsafe fn this_(&self) -> Local<Object> {
        Local::from_slot(self.values.p().cast::<usize>().offset(Self::RECEIVER_INDEX as isize))
    }

    #[inline(always)]
    pub unsafe fn data_v2(&self) -> Local<Data> {
        let target = Local::<Data>::from_slot(self.values.p().cast::<usize>().offset(Self::TARGET_INDEX as isize));
        get_function_template_data_v2(self.get_isolate(), target)
    }

    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> {
        Ptr::new(*self.values.p().cast::<usize>().offset(Self::ISOLATE_INDEX as isize) as *mut Isolate)
    }

    #[inline(always)]
    pub unsafe fn get_return_value(&self) -> ReturnValue<()> {
        ReturnValue::new(self.values.p().cast::<usize>().offset(Self::RETURN_VALUE_INDEX as isize))
    }

    #[inline(always)]
    pub unsafe fn length(&self) -> i32 { self.values[Self::ARGC_INDEX as usize] as i32 }
}

rt::forward!(FunctionCallbackInfo<Value> as Index: index(&self, i: i32) -> Local<Value> = Self::index);
rt::forward!(FunctionCallbackInfo<()> as Index: index(&self, i: i32) -> Local<Value> = Self::index);
rt::forward!(FunctionCallbackInfo<Value> as This: this__(&self) -> Local<Object> = Self::this_);
rt::forward!(FunctionCallbackInfo<()> as This: this__(&self) -> Local<Object> = Self::this_);
rt::forward!(FunctionCallbackInfo<Value> as DataV2: data_v2(&self) -> Local<Data> = Self::data_v2);
rt::forward!(FunctionCallbackInfo<()> as DataV2: data_v2(&self) -> Local<Data> = Self::data_v2);
rt::forward!(FunctionCallbackInfo<Value> as api::GetIsolate: get_isolate(&self) -> Ptr<Isolate> = Self::get_isolate);
rt::forward!(FunctionCallbackInfo<()> as api::GetIsolate: get_isolate(&self) -> Ptr<Isolate> = Self::get_isolate);
rt::forward!(FunctionCallbackInfo<Value> as GetReturnValue_2<Value>: get_return_value(&self) -> ReturnValue<Value> = Self::get_return_value);
rt::forward!(FunctionCallbackInfo<()> as GetReturnValue_2<()>: get_return_value(&self) -> ReturnValue<()> = Self::get_return_value);
rt::forward!(FunctionCallbackInfo<Value> as Length: length(&self) -> i32 = Self::length);
rt::forward!(FunctionCallbackInfo<()> as Length: length(&self) -> i32 = Self::length);

impl<T: Copy> PropertyCallbackInfo<T> {
    /// Indicates whether this is a named accessor/interceptor callback call
    /// or an indexed one.
    #[inline(always)]
    pub unsafe fn is_named<const N: u32>(&self) -> bool {
        Internals::smi_value(*self.args.p().cast::<usize>().offset(N as isize))
            == Internals::FRAME_TYPE_API_NAMED_ACCESSOR_EXIT
    }

    /// \return The data set in the callback configuration as `v8::Data`.
    #[inline(always)]
    pub unsafe fn data_v2<const N: u32>(&self) -> Local<Data>
    where
        Self: GetIsolate,
    {
        let callback_info = *self.args.p().cast::<usize>().offset(N as isize);
        let data = Internals::read_tagged_pointer_field(callback_info, Internals::CALLBACK_INFO_DATA_OFFSET);
        Local::<Data>::make_usize(<Self as GetIsolate>::get_isolate(self), data)
    }

    /// For [[Set]], [[define_own_property]] and [[Delete]] operations (i.e.
    /// for setter/definer/deleter callbacks) indicates whether type_error
    /// should be thrown upon operation failure. The callback should throw
    /// type_error only if it's necessary to provide more details than a default
    /// error thrown by V8 contains in this case.
    ///
    /// \return True if the intercepted function should throw if an error occurs.
    /// Usually, `true` corresponds to `'use strict'` execution mode.
    ///
    /// \note Always `false` when the operation was initiated by respecive
    /// `Reflect` call (i.e. `Reflect.set()`, `Reflect.defineProperty()` and
    /// `Reflect.deleteProperty()`).
    #[inline(always)]
    pub unsafe fn should_throw_on_error_2(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn should_throw_on_error<const N: u32>(&self) -> bool
    where
        Self: GetIsolate,
    {
        if *self.args.p().cast::<usize>().offset(N as isize)
            != Internals::integral_to_smi_i32(Internals::INFER_SHOULD_THROW_MODE)
        {
            return *self.args.p().cast::<usize>().offset(N as isize)
                != Internals::integral_to_smi_i32(Internals::DONT_THROW);
        }
        should_throw_on_error(<Self as GetIsolate>::get_isolate(self).cast())
    }
}

impl PropertyCallbackInfo<Array> {
    /// \return The isolate of the property access.
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> {
        *self.args.p().cast::<usize>().offset(Self::ISOLATE_INDEX as isize).cast::<Ptr<Isolate>>()
    }

    /// \return The object in the prototype chain of the receiver that has the
    /// interceptor. Suppose you have `x` and its prototype is `y`, and `y`
    /// has an interceptor. Then `info.This()` is `x` and `info.Holder()` is `y`.
    /// In case the property is installed on the global object the Holder()
    /// would return the global proxy.
    #[inline(always)]
    pub unsafe fn holder(&self) -> Local<Object> {
        Local::from_slot(self.args.p().cast::<usize>().offset(Self::HOLDER_INDEX as isize))
    }

    /// \return The return value of the callback.
    /// Can be changed by calling Set().
    /// \code
    /// info.GetReturnValue().Set(...)
    /// \endcode
    #[inline(always)]
    pub unsafe fn get_return_value(&self) -> ReturnValue<Array> {
        ReturnValue::new(self.args.p().cast::<usize>().offset(Self::RETURN_VALUE_INDEX as isize))
    }
}

impl PropertyCallbackInfo<Boolean> {
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> {
        *self.args.p().cast::<usize>().offset(Self::ISOLATE_INDEX as isize).cast::<Ptr<Isolate>>()
    }

    #[inline(always)]
    pub unsafe fn holder(&self) -> Local<Object> {
        Local::from_slot(self.args.p().cast::<usize>().offset(Self::HOLDER_INDEX as isize))
    }

    #[inline(always)]
    pub unsafe fn get_return_value(&self) -> ReturnValue<Boolean> {
        ReturnValue::new(self.args.p().cast::<usize>().offset(Self::RETURN_VALUE_INDEX as isize))
    }
}

impl PropertyCallbackInfo<Integer> {
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> {
        *self.args.p().cast::<usize>().offset(Self::ISOLATE_INDEX as isize).cast::<Ptr<Isolate>>()
    }

    #[inline(always)]
    pub unsafe fn holder(&self) -> Local<Object> {
        Local::from_slot(self.args.p().cast::<usize>().offset(Self::HOLDER_INDEX as isize))
    }

    #[inline(always)]
    pub unsafe fn get_return_value(&self) -> ReturnValue<Integer> {
        ReturnValue::new(self.args.p().cast::<usize>().offset(Self::RETURN_VALUE_INDEX as isize))
    }
}

impl PropertyCallbackInfo<Value> {
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> {
        *self.args.p().cast::<usize>().offset(Self::ISOLATE_INDEX as isize).cast::<Ptr<Isolate>>()
    }

    #[inline(always)]
    pub unsafe fn holder(&self) -> Local<Object> {
        Local::from_slot(self.args.p().cast::<usize>().offset(Self::HOLDER_INDEX as isize))
    }

    #[inline(always)]
    pub unsafe fn get_return_value(&self) -> ReturnValue<Value> {
        ReturnValue::new(self.args.p().cast::<usize>().offset(Self::RETURN_VALUE_INDEX as isize))
    }
}

impl PropertyCallbackInfo<()> {
    #[inline(always)]
    pub unsafe fn get_isolate(&self) -> Ptr<Isolate> {
        *self.args.p().cast::<usize>().offset(Self::ISOLATE_INDEX as isize).cast::<Ptr<Isolate>>()
    }

    #[inline(always)]
    pub unsafe fn holder(&self) -> Local<Object> {
        Local::from_slot(self.args.p().cast::<usize>().offset(Self::HOLDER_INDEX as isize))
    }
}

rt::forward!(PropertyCallbackInfo<Array> as GetIsolate: get_isolate(&self) -> Ptr<Isolate> = Self::get_isolate);
rt::forward!(PropertyCallbackInfo<Boolean> as GetIsolate: get_isolate(&self) -> Ptr<Isolate> = Self::get_isolate);
rt::forward!(PropertyCallbackInfo<Integer> as GetIsolate: get_isolate(&self) -> Ptr<Isolate> = Self::get_isolate);
rt::forward!(PropertyCallbackInfo<Value> as GetIsolate: get_isolate(&self) -> Ptr<Isolate> = Self::get_isolate);
rt::forward!(PropertyCallbackInfo<()> as GetIsolate: get_isolate(&self) -> Ptr<Isolate> = Self::get_isolate);

pub trait GetIsolate: Sized {
    unsafe fn get_isolate(&self) -> Ptr<Isolate>;
}

rt::forward!(PropertyCallbackInfo<Array> as Holder: holder(&self) -> Local<Object> = Self::holder);
rt::forward!(PropertyCallbackInfo<Boolean> as Holder: holder(&self) -> Local<Object> = Self::holder);
rt::forward!(PropertyCallbackInfo<Integer> as Holder: holder(&self) -> Local<Object> = Self::holder);
rt::forward!(PropertyCallbackInfo<Value> as Holder: holder(&self) -> Local<Object> = Self::holder);
rt::forward!(PropertyCallbackInfo<Array> as GetReturnValue<Array>: get_return_value(&self) -> ReturnValue<Array> = Self::get_return_value);
rt::forward!(PropertyCallbackInfo<Boolean> as GetReturnValue<Boolean>: get_return_value(&self) -> ReturnValue<Boolean> = Self::get_return_value);
rt::forward!(PropertyCallbackInfo<Integer> as GetReturnValue<Integer>: get_return_value(&self) -> ReturnValue<Integer> = Self::get_return_value);
rt::forward!(PropertyCallbackInfo<Value> as GetReturnValue<Value>: get_return_value(&self) -> ReturnValue<Value> = Self::get_return_value);

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_function_callback.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
