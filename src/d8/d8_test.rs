// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-test.cc

use crate::imports::strcmp;
use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView, BackingStore};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunction_3f67, CFunctionBuilderWithFunction_d2c8,
    FastApiCallbackOptions, FastOneByteString, c_function_info_int64_representation, kFastAPIPointerTag,
};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo_Value, PropertyCallbackInfo_Value, ReturnValue_Value};
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    HandleScope, Local_Array, Local_ArrayBufferBase, Local_BigInt, Local_Context, Local_Data, Local_External,
    Local_Function, Local_FunctionTemplate, Local_Name, Local_Number, Local_Object, Local_ObjectTemplate,
    Local_Signature, Local_TypedArray, Local_Uint8Array, Local_Value, Local_WasmMemoryObject, MaybeLocal_Context,
    MaybeLocal_Function, MaybeLocal_Number, MaybeLocal_Object, MaybeLocal_String_, MaybeLocal_Value,
};
use crate::include::v8_maybe::{Maybe_f64, Maybe_i32, Maybe_isize, Maybe_u32};
use crate::include::v8_object::{None_, Object, kEmbedderDataTypeTagDefault, side_effect_type};
use crate::include::v8_primitive::{BigInt, Integer, Null, Number, String_, String__Utf8Value, Undefined, new_string_type};
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, Signature, Template, constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_typed_array::TypedArray;
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::__math::traits::{isfinite, isfinite_f64, isnan_f64};
use crate::src::api::api::TryToCopyAndConvertArrayToCppBuffer_2048_f64;
use crate::src::base::bounds::IsInRange_i32_i32;
use crate::src::base::logging::{
    CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpGTImpl_i32_i32, V8_Fatal,
};
use crate::src::base::macros::Use;
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_f64, IsValueInRangeForNumericType_isize_f64, IsValueInRangeForNumericType_u32_f64,
    IsValueInRangeForNumericType_usize_f64,
};
use crate::src::common::globals::{kMaxSafeInteger, kMinSafeInteger};
use crate::src::copies::base::logging::{
    CmpEQImpl_i32_isize, CmpEQImpl_i32_u32, CmpEQImpl_isize_isize, CmpEQImpl_u32_u32, CmpLEImpl_f64_f64,
};
use crate::src::copies::lib::span::span_const_CFunction;
use crate::src::d8::copies::include::v8_fast_api_calls::{
    CFunctionBuilderWithFunction_00e1, CFunctionBuilderWithFunction_0410, CFunctionBuilderWithFunction_06cc,
    CFunctionBuilderWithFunction_1297, CFunctionBuilderWithFunction_1bf2, CFunctionBuilderWithFunction_230c,
    CFunctionBuilderWithFunction_247d, CFunctionBuilderWithFunction_2ecd, CFunctionBuilderWithFunction_3e84,
    CFunctionBuilderWithFunction_48db, CFunctionBuilderWithFunction_4a85, CFunctionBuilderWithFunction_5546,
    CFunctionBuilderWithFunction_61ba, CFunctionBuilderWithFunction_7f96, CFunctionBuilderWithFunction_c01c,
    CFunctionBuilderWithFunction_c9a9, CFunctionBuilderWithFunction_cbf0, CFunctionBuilderWithFunction_d03b,
    CFunctionBuilderWithFunction_d515, CFunctionBuilderWithFunction_d59b, CFunctionBuilderWithFunction_d5dc,
    CFunctionBuilderWithFunction_ddef, CFunctionBuilderWithFunction_eb13,
};
use crate::src::d8::d8::{PerIsolateData, Shell};
use crate::src::flags::flags::v8_flags;

pub const kFastCApiTag: u16 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastCApiObject {
    pub fast_call_count_: i32,
    pub slow_call_count_: i32,
    pub attribute_value_: i32,
    pub supports_fp_params_: bool,
}

impl FastCApiObject {
    #[inline]
    pub unsafe fn ThrowNoFallbackFastCallback(receiver: Local_Object) -> i32 {
        let mut self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            self_ = Self::instance();
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let isolate = Isolate::GetCurrent();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        rt::local!(context_scope, Context_Scope);
        Context_Scope::ctor(context_scope, context);
        let _context_scope = rt::guard(context_scope);
        Isolate::ThrowError_29(isolate, c"Exception from fast callback".as_ptr() as *const [i8; 29]);
        0
    }

    pub unsafe fn ThrowNoFallbackFastCallback_plain(p0: usize) -> i32 {
        Self::ThrowNoFallbackFastCallback(rt::same_bytes(p0))
    }

    #[inline]
    pub unsafe fn ThrowFallbackSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        Isolate::ThrowError_29(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"Exception from slow callback".as_ptr() as *const [i8; 29],
        );
    }

    #[inline]
    pub unsafe fn CopyStringFastCallback(
        receiver: Local_Object,
        source: *const FastOneByteString,
        out: Local_Object,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsUint8Array(Local_Object::op_arrow(&raw const out) as *const Value) {
            Isolate::ThrowError_66(
                (*options).isolate,
                c"Invalid parameter, the second parameter has to be a a Uint8Array.".as_ptr() as *const [i8; 66],
            );
            return;
        }
        let array: Local_Uint8Array = out.As_Uint8Array();
        if TypedArray::Length(Local_Uint8Array::op_arrow(&raw const array) as *mut TypedArray)
            < (*source).length as usize
        {
            Isolate::ThrowError_51(
                (*options).isolate,
                c"Invalid parameter, destination array is too small.".as_ptr() as *const [i8; 51],
            );
            return;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_Uint8Array::op_arrow(&raw const array) as *mut ArrayBufferView,
        ))) as *mut u8;
        rt::memcpy(memory as *mut rt::c_void, (*source).data as *const rt::c_void, (*source).length as usize);
    }

    pub unsafe fn CopyStringFastCallback_plain(
        p0: usize,
        p1: *const FastOneByteString,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) {
        Self::CopyStringFastCallback(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn CopyStringSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn AddAllFastCallback(
        receiver: Local_Object,
        arg_i32: i32,
        arg_u32: u32,
        arg_i64: isize,
        arg_u64: usize,
        arg_f32: f32,
        arg_f64: f64,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        arg_i32 as f64 + arg_u32 as f64 + arg_i64 as f64 + arg_u64 as f64 + arg_f32 as f64 + arg_f64
    }

    pub unsafe fn AddAllFastCallback_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: isize,
        p4: usize,
        p5: f32,
        p6: f64,
        p7: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::AddAllFastCallback(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, p7)
    }

    #[inline]
    pub unsafe fn AddAllFastCallbackNoOptions(
        receiver: Local_Object,
        arg_i32: i32,
        arg_u32: u32,
        arg_i64: isize,
        arg_u64: usize,
        arg_f32: f32,
        arg_f64: f64,
    ) -> f64 {
        let mut self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            self_ = Self::instance();
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        arg_i32 as f64 + arg_u32 as f64 + arg_i64 as f64 + arg_u64 as f64 + arg_f32 as f64 + arg_f64
    }

    pub unsafe fn AddAllFastCallbackNoOptions_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: isize,
        p4: usize,
        p5: f32,
        p6: f64,
    ) -> f64 {
        Self::AddAllFastCallbackNoOptions(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6)
    }

    #[inline]
    pub unsafe fn AddAllSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            sum += Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 2
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            sum += Maybe_isize::FromJust(&mut Value::IntegerValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 3
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
        {
            sum += Maybe_isize::FromJust(&mut Value::IntegerValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 4
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
        {
            sum += Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)),
                Isolate::GetCurrentContext(isolate),
            ));
        } else {
            sum += f64::NAN;
        }
        if FunctionCallbackInfo_Value::Length(info) > 5
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 5)))
        {
            sum += Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 5)),
                Isolate::GetCurrentContext(isolate),
            ));
        } else {
            sum += f64::NAN;
        }
        ReturnValue_Value::Set_Number(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Number::New(isolate, sum));
    }

    #[inline]
    pub unsafe fn AddAllSequenceJSArrayHelper(isolate: *mut Isolate, seq_arg: Local_Array) -> f64 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            // TODO(418936518): The code below may trigger deopt. Once deopt support
            // for fast API calls with return values is supported, remove this early
            // return here again.
            return 0.0;
        }
        let mut sum: f64 = 0.0;
        let length = Array::Length(Local_Array::op_arrow(&raw const seq_arg));
        if length > 1024 {
            Isolate::ThrowError_53(
                isolate,
                c"Invalid length of array, must be between 0 and 1024.".as_ptr() as *const [i8; 53],
            );
            return sum;
        }
        for i in 0..length {
            let mut maybe_element = Object::Get_Local_Context_Local_Value(
                Local_Array::op_arrow(&raw const seq_arg) as *mut Object,
                Isolate::GetCurrentContext(isolate),
                Local_Value::new_Integer(Integer::NewFromUnsigned(isolate, i)),
            );
            if maybe_element.IsEmpty() {
                return sum;
            }
            let element = MaybeLocal_Value::ToLocalChecked(&raw mut maybe_element);
            if Value::IsNumber(Local_Value::op_arrow(&raw const element)) {
                let value =
                    Number::Value(Local_Number::op_arrow(&MaybeLocal_Number::ToLocalChecked(&mut Value::ToNumber(
                        Local_Value::op_arrow(&raw const element),
                        Isolate::GetCurrentContext(isolate),
                    ))));
                sum += value;
            } else if !Value::IsUndefined(Local_Value::op_arrow(&raw const element)) {
                Isolate::ThrowError_35(isolate, c"unexpected element type in JSArray".as_ptr() as *const [i8; 35]);
                return sum;
            }
        }
        sum
    }

    #[inline]
    pub unsafe fn AddAllSequenceFastCallback(
        receiver: Local_Object,
        seq_arg: Local_Object,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        if Value::IsUint32Array(Local_Object::op_arrow(&raw const seq_arg) as *const Value) {
            return Self::AddAllTypedArrayFastCallback_u32(receiver, Local_Value::new_Object(seq_arg), options);
        }
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsArray(Local_Object::op_arrow(&raw const seq_arg) as *const Value) {
            Isolate::ThrowError_50(
                (*options).isolate,
                c"This method expects an array as a first argument.".as_ptr() as *const [i8; 50],
            );
            return 0.0;
        }
        let array: Local_Array = seq_arg.As_Array();
        let length = Array::Length(Local_Array::op_arrow(&raw const array));
        if length > 1024 {
            Isolate::ThrowError_53(
                (*options).isolate,
                c"Invalid length of array, must be between 0 and 1024.".as_ptr() as *const [i8; 53],
            );
            return 0.0;
        }
        rt::local!(buffer, [f64; 1024]);
        let result = TryToCopyAndConvertArrayToCppBuffer_2048_f64(array, buffer as *mut f64, 1024);
        if !result {
            return Self::AddAllSequenceJSArrayHelper((*options).isolate, array);
        }
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *(buffer as *mut f64).offset(i as isize);
        }
        sum
    }

    pub unsafe fn AddAllSequenceFastCallback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::AddAllSequenceFastCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllSequenceSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1 {
            (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
            Isolate::ThrowError_42(isolate, c"This method expects at least 1 arguments.".as_ptr() as *const [i8; 42]);
            return;
        }
        if Value::IsTypedArray(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            Self::AddAllTypedArraySlowCallback(info);
            return;
        }
        if Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            Self::AddAllSlowCallback(info);
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if Value::IsUndefined(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            let dummy_result: f64 = 0.0;
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, dummy_result),
            );
            return;
        }
        if !Value::IsArray(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            Isolate::ThrowError_50(
                isolate,
                c"This method expects an array as a first argument.".as_ptr() as *const [i8; 50],
            );
            return;
        }
        let seq_arg: Local_Array = FunctionCallbackInfo_Value::op_index(info, 0).As_Array();
        let sum = Self::AddAllSequenceJSArrayHelper(isolate, seq_arg);
        ReturnValue_Value::Set_Number(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Number::New(isolate, sum));
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_f64(
        receiver: Local_Object,
        typed_array_arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local_Value::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_54(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView,
        ))) as *mut f64;
        let length: usize = ArrayBufferView::ByteLength(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView
        ) / size_of::<f64>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i);
        }
        sum
    }

    pub unsafe fn AddAllTypedArrayFastCallback_f64_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::AddAllTypedArrayFastCallback_f64(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_f32(
        receiver: Local_Object,
        typed_array_arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local_Value::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_54(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView,
        ))) as *mut f32;
        let length: usize = ArrayBufferView::ByteLength(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView
        ) / size_of::<f32>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn AddAllTypedArrayFastCallback_f32_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::AddAllTypedArrayFastCallback_f32(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_i32(
        receiver: Local_Object,
        typed_array_arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local_Value::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_54(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView,
        ))) as *mut i32;
        let length: usize = ArrayBufferView::ByteLength(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView
        ) / size_of::<i32>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn AddAllTypedArrayFastCallback_i32_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::AddAllTypedArrayFastCallback_i32(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_isize(
        receiver: Local_Object,
        typed_array_arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local_Value::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_54(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView,
        ))) as *mut isize;
        let length: usize = ArrayBufferView::ByteLength(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView
        ) / size_of::<isize>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn AddAllTypedArrayFastCallback_isize_plain(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::AddAllTypedArrayFastCallback_isize(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_u8(
        receiver: Local_Object,
        typed_array_arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local_Value::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_54(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView,
        ))) as *mut u8;
        let length = ArrayBufferView::ByteLength(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView
        );
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn AddAllTypedArrayFastCallback_u8_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::AddAllTypedArrayFastCallback_u8(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_u32(
        receiver: Local_Object,
        typed_array_arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local_Value::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_54(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView,
        ))) as *mut u32;
        let length: usize = ArrayBufferView::ByteLength(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView
        ) / size_of::<u32>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn AddAllTypedArrayFastCallback_u32_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::AddAllTypedArrayFastCallback_u32(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_usize(
        receiver: Local_Object,
        typed_array_arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local_Value::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_54(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory = ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView,
        ))) as *mut usize;
        let length: usize = ArrayBufferView::ByteLength(
            Local_TypedArray::op_arrow(&typed_array_arg.As_TypedArray()) as *mut ArrayBufferView
        ) / size_of::<usize>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn AddAllTypedArrayFastCallback_usize_plain(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::AddAllTypedArrayFastCallback_usize(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn AddAllTypedArraySlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1 {
            Isolate::ThrowError_42(isolate, c"This method expects at least 1 arguments.".as_ptr() as *const [i8; 42]);
            return;
        }
        if !Value::IsTypedArray(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            Isolate::ThrowError_55(
                isolate,
                c"This method expects a TypedArray as a second argument.".as_ptr() as *const [i8; 55],
            );
            return;
        }
        let typed_array_arg: Local_TypedArray = FunctionCallbackInfo_Value::op_index(info, 0).As_TypedArray();
        let length = TypedArray::Length(Local_TypedArray::op_arrow(&raw const typed_array_arg));
        let data = BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local_ArrayBufferBase::op_arrow(&ArrayBufferView::GetBuffer(
                Local_TypedArray::op_arrow(&raw const typed_array_arg) as *mut ArrayBufferView,
            ))))
            .0
            .op_arrow(),
        );
        if Value::IsUint8Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsInt32Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsUint32Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsBigInt64Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsBigUint64Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
        {
            let mut sum: isize = 0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if Value::IsUint8Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value) {
                    sum = sum.wrapping_add(*(data as *mut u8).offset(i as isize) as isize);
                } else if Value::IsInt32Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value) {
                    sum = sum.wrapping_add(*(data as *mut i32).offset(i as isize) as isize);
                } else if Value::IsUint32Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value) {
                    sum = sum.wrapping_add(*(data as *mut u32).offset(i as isize) as isize);
                } else if Value::IsBigInt64Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum = sum.wrapping_add(*(data as *mut isize).offset(i as isize));
                } else if Value::IsBigUint64Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum = (sum as usize).wrapping_add(*(data as *mut usize).offset(i as isize)) as isize;
                }
                i = i.wrapping_add(1);
            }
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, sum as f64),
            );
        } else if Value::IsFloat32Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsFloat64Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
        {
            let mut sum: f64 = 0.0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if Value::IsFloat32Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value) {
                    sum += *(data as *mut f32).offset(i as isize) as f64;
                } else if Value::IsFloat64Array(Local_TypedArray::op_arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum += *(data as *mut f64).offset(i as isize);
                }
                i = i.wrapping_add(1);
            }
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, sum),
            );
        } else {
            Isolate::ThrowError_34(isolate, c"TypedArray type is not supported.".as_ptr() as *const [i8; 34]);
            return;
        }
    }

    #[inline]
    pub unsafe fn Add32BitIntFastCallback(
        receiver: Local_Object,
        arg_i32: i32,
        arg_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        (arg_i32 as u32).wrapping_add(arg_u32) as i32
    }

    pub unsafe fn Add32BitIntFastCallback_plain(p0: usize, p1: i32, p2: u32, p3: *mut FastApiCallbackOptions) -> i32 {
        Self::Add32BitIntFastCallback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn Add32BitIntSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            sum += Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        ReturnValue_Value::Set_Number(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Number::New(isolate, sum));
    }

    #[inline]
    pub unsafe fn AddAll32BitIntFastCallback_8Args(
        receiver: Local_Object,
        arg1_i32: i32,
        arg2_i32: i32,
        arg3_i32: i32,
        arg4_u32: u32,
        arg5_u32: u32,
        arg6_u32: u32,
        arg7_u32: u32,
        arg8_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result: isize = (arg1_i32 as isize)
            .wrapping_add(arg2_i32 as isize)
            .wrapping_add(arg3_i32 as isize)
            .wrapping_add(arg4_u32 as isize)
            .wrapping_add(arg5_u32 as isize)
            .wrapping_add(arg6_u32 as isize)
            .wrapping_add(arg7_u32 as isize)
            .wrapping_add(arg8_u32 as isize);
        if result > 2147483647 {
            return i32::MAX;
        }
        if result < (-2147483647i32).wrapping_sub(1) as isize {
            return (-2147483647i32).wrapping_sub(1);
        }
        result as i32
    }

    pub unsafe fn AddAll32BitIntFastCallback_8Args_plain(
        p0: usize,
        p1: i32,
        p2: i32,
        p3: i32,
        p4: u32,
        p5: u32,
        p6: u32,
        p7: u32,
        p8: u32,
        p9: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::AddAll32BitIntFastCallback_8Args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, p7, p8, p9)
    }

    #[inline]
    pub unsafe fn AddAll32BitIntFastCallback_6Args(
        receiver: Local_Object,
        arg1_i32: i32,
        arg2_i32: i32,
        arg3_i32: i32,
        arg4_u32: u32,
        arg5_u32: u32,
        arg6_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result: isize = (arg1_i32 as isize)
            .wrapping_add(arg2_i32 as isize)
            .wrapping_add(arg3_i32 as isize)
            .wrapping_add(arg4_u32 as isize)
            .wrapping_add(arg5_u32 as isize)
            .wrapping_add(arg6_u32 as isize);
        if result > 2147483647 {
            return i32::MAX;
        }
        if result < (-2147483647i32).wrapping_sub(1) as isize {
            return (-2147483647i32).wrapping_sub(1);
        }
        result as i32
    }

    pub unsafe fn AddAll32BitIntFastCallback_6Args_plain(
        p0: usize,
        p1: i32,
        p2: i32,
        p3: i32,
        p4: u32,
        p5: u32,
        p6: u32,
        p7: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::AddAll32BitIntFastCallback_6Args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, p7)
    }

    #[inline]
    pub unsafe fn AddAll32BitIntFastCallback_5Args(
        receiver: Local_Object,
        arg1_i32: i32,
        arg2_i32: i32,
        arg3_i32: i32,
        arg4_u32: u32,
        arg5_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::AddAll32BitIntFastCallback_6Args(receiver, arg1_i32, arg2_i32, arg3_i32, arg4_u32, arg5_u32, 0, options)
    }

    pub unsafe fn AddAll32BitIntFastCallback_5Args_plain(
        p0: usize,
        p1: i32,
        p2: i32,
        p3: i32,
        p4: u32,
        p5: u32,
        p6: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::AddAll32BitIntFastCallback_5Args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6)
    }

    #[inline]
    pub unsafe fn AddAll32BitIntSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            sum += Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            sum += Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 2
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            sum += Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 3
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
        {
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 4
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
        {
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 5
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 5)))
        {
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 5)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 7
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 6)))
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 7)))
        {
            // info[6] and info[7] only get handled together, because we want to
            // have functions in the list of overloads with 6 parameters and with 8
            // parameters, but not with 7 parameters.
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 6)),
                context,
            )) as f64;
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 7)),
                context,
            )) as f64;
        }
        ReturnValue_Value::Set_Number(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Number::New(isolate, sum));
    }

    #[inline]
    pub unsafe fn AddAllAnnotateFastCallback_2(
        receiver: Local_Object,
        arg_i32: i32,
        arg_u32: u32,
        arg_i64: isize,
        arg_u64: usize,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        arg_i32 as f64 + arg_u32 as f64 + arg_i64 as f64 + arg_u64 as f64
    }

    pub unsafe fn AddAllAnnotateFastCallback_2_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: isize,
        p4: usize,
        p5: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::AddAllAnnotateFastCallback_2(rt::same_bytes(p0), p1, p2, p3, p4, p5)
    }

    #[inline]
    pub unsafe fn AddAllAnnotateSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            sum += Maybe_i32::FromJust(&mut Value::Int32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 2
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            sum += Maybe_u32::FromJust(&mut Value::Uint32Value(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 3
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)))
        {
            sum += Maybe_isize::FromJust(&mut Value::IntegerValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 3)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo_Value::Length(info) > 4
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)))
        {
            sum += Maybe_isize::FromJust(&mut Value::IntegerValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 4)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        ReturnValue_Value::Set_Number(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Number::New(isolate, sum));
    }

    #[inline]
    pub unsafe fn EnforceRangeCompare_i32(
        receiver: Local_Object,
        real_arg: f64,
        checked_arg: i32,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if !IsValueInRangeForNumericType_i32_f64(real_arg) {
            return false;
        }
        rt::f64_to_i32(real_arg) == checked_arg
    }

    pub unsafe fn EnforceRangeCompare_i32_plain(p0: usize, p1: f64, p2: i32, p3: *mut FastApiCallbackOptions) -> bool {
        Self::EnforceRangeCompare_i32(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn EnforceRangeCompare_isize(
        receiver: Local_Object,
        real_arg: f64,
        checked_arg: isize,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if !IsValueInRangeForNumericType_isize_f64(real_arg) {
            return false;
        }
        rt::f64_to_isize(real_arg) == checked_arg
    }

    pub unsafe fn EnforceRangeCompare_isize_plain(
        p0: usize,
        p1: f64,
        p2: isize,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::EnforceRangeCompare_isize(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn EnforceRangeCompare_u32(
        receiver: Local_Object,
        real_arg: f64,
        checked_arg: u32,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if !IsValueInRangeForNumericType_u32_f64(real_arg) {
            return false;
        }
        rt::f64_to_u32(real_arg) == checked_arg
    }

    pub unsafe fn EnforceRangeCompare_u32_plain(p0: usize, p1: f64, p2: u32, p3: *mut FastApiCallbackOptions) -> bool {
        Self::EnforceRangeCompare_u32(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn EnforceRangeCompare_usize(
        receiver: Local_Object,
        real_arg: f64,
        checked_arg: usize,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if !IsValueInRangeForNumericType_usize_f64(real_arg) {
            return false;
        }
        rt::f64_to_usize(real_arg) == checked_arg
    }

    pub unsafe fn EnforceRangeCompare_usize_plain(
        p0: usize,
        p1: f64,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::EnforceRangeCompare_usize(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn EnforceRangeCompareSlowCallback_i32(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_i32_f64(real_arg);
        if in_range {
            let mut checked_arg: i32 = 0;
            if FunctionCallbackInfo_Value::Length(info) > 1
                && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            {
                let checked_arg_as_double = Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_i32_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_i32(checked_arg_as_double);
                }
            }
            ReturnValue_Value::Set_bool(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                rt::f64_to_i32(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_23(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Argument out of range.".as_ptr() as *const [i8; 23],
            );
        }
    }

    #[inline]
    pub unsafe fn EnforceRangeCompareSlowCallback_isize(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_isize_f64(real_arg);
        if in_range {
            let mut checked_arg: isize = 0;
            if FunctionCallbackInfo_Value::Length(info) > 1
                && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            {
                let checked_arg_as_double = Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_isize_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_isize(checked_arg_as_double);
                }
            }
            ReturnValue_Value::Set_bool(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                rt::f64_to_isize(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_23(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Argument out of range.".as_ptr() as *const [i8; 23],
            );
        }
    }

    #[inline]
    pub unsafe fn EnforceRangeCompareSlowCallback_u32(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_u32_f64(real_arg);
        if in_range {
            let mut checked_arg: u32 = 0;
            if FunctionCallbackInfo_Value::Length(info) > 1
                && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            {
                let checked_arg_as_double = Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_u32_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_u32(checked_arg_as_double);
                }
            }
            ReturnValue_Value::Set_bool(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                rt::f64_to_u32(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_23(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Argument out of range.".as_ptr() as *const [i8; 23],
            );
        }
    }

    #[inline]
    pub unsafe fn EnforceRangeCompareSlowCallback_usize(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 0
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_usize_f64(real_arg);
        if in_range {
            let mut checked_arg: usize = 0;
            if FunctionCallbackInfo_Value::Length(info) > 1
                && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
            {
                let checked_arg_as_double = Maybe_f64::FromJust(&mut Value::NumberValue(
                    Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_usize_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_usize(checked_arg_as_double);
                }
            }
            ReturnValue_Value::Set_bool(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                rt::f64_to_usize(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_23(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Argument out of range.".as_ptr() as *const [i8; 23],
            );
        }
    }

    #[inline]
    pub unsafe fn ClampCompareCompute_i32(in_range: bool, real_arg: f64, mut checked_arg: i32) -> f64 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: i32 = i32::MIN;
            let mut upper_bound: i32 = i32::MAX;
            if (lower_bound as f64) < kMinSafeInteger {
                lower_bound = rt::f64_to_i32(kMinSafeInteger);
            }
            if upper_bound as f64 > kMaxSafeInteger {
                upper_bound = rt::f64_to_i32(kMaxSafeInteger);
            }
            rt::check!(!isnan_f64(real_arg), V8_Fatal, c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                let _cmp = CmpEQImpl_i32_i32(lower_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                let _cmp = CmpEQImpl_i32_i32(upper_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"upper_bound == checked_arg");
            } else {
                rt::fatal!(V8_Fatal, c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = CmpLEImpl_f64_f64(diff, 0.5);
                rt::check!(_cmp, V8_Fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    let _cmp = CmpEQImpl_i32_i32(0, checked_arg % 2);
                    rt::check!(_cmp, V8_Fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                let _cmp = CmpEQImpl_i32_i32(rt::f64_to_i32(real_arg), checked_arg);
                rt::check!(_cmp, V8_Fatal, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn ClampCompareCompute_isize(in_range: bool, real_arg: f64, mut checked_arg: isize) -> f64 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: isize = isize::MIN;
            let mut upper_bound: isize = isize::MAX;
            if (lower_bound as f64) < kMinSafeInteger {
                lower_bound = rt::f64_to_isize(kMinSafeInteger);
            }
            if upper_bound as f64 > kMaxSafeInteger {
                upper_bound = rt::f64_to_isize(kMaxSafeInteger);
            }
            rt::check!(!isnan_f64(real_arg), V8_Fatal, c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                let _cmp = CmpEQImpl_isize_isize(lower_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                let _cmp = CmpEQImpl_isize_isize(upper_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"upper_bound == checked_arg");
            } else {
                rt::fatal!(V8_Fatal, c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = CmpLEImpl_f64_f64(diff, 0.5);
                rt::check!(_cmp, V8_Fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    let _cmp = CmpEQImpl_i32_isize(0, checked_arg % 2);
                    rt::check!(_cmp, V8_Fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                let _cmp = CmpEQImpl_isize_isize(rt::f64_to_isize(real_arg), checked_arg);
                rt::check!(_cmp, V8_Fatal, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn ClampCompareCompute_u32(in_range: bool, real_arg: f64, mut checked_arg: u32) -> f64 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: u32 = u32::MIN;
            let mut upper_bound: u32 = u32::MAX;
            if (lower_bound as f64) < kMinSafeInteger {
                lower_bound = rt::f64_to_u32(kMinSafeInteger);
            }
            if upper_bound as f64 > kMaxSafeInteger {
                upper_bound = rt::f64_to_u32(kMaxSafeInteger);
            }
            rt::check!(!isnan_f64(real_arg), V8_Fatal, c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                let _cmp = CmpEQImpl_u32_u32(lower_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                let _cmp = CmpEQImpl_u32_u32(upper_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"upper_bound == checked_arg");
            } else {
                rt::fatal!(V8_Fatal, c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = CmpLEImpl_f64_f64(diff, 0.5);
                rt::check!(_cmp, V8_Fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    let _cmp = CmpEQImpl_i32_u32(0, checked_arg % 2);
                    rt::check!(_cmp, V8_Fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                let _cmp = CmpEQImpl_u32_u32(rt::f64_to_u32(real_arg), checked_arg);
                rt::check!(_cmp, V8_Fatal, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn ClampCompareCompute_usize(in_range: bool, real_arg: f64, mut checked_arg: usize) -> f64 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: usize = usize::MIN;
            let mut upper_bound: usize = usize::MAX;
            if (lower_bound as f64) < kMinSafeInteger {
                lower_bound = rt::f64_to_usize(kMinSafeInteger);
            }
            if upper_bound as f64 > kMaxSafeInteger {
                upper_bound = rt::f64_to_usize(kMaxSafeInteger);
            }
            rt::check!(!isnan_f64(real_arg), V8_Fatal, c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                let _cmp = CmpEQImpl_usize_usize(lower_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                let _cmp = CmpEQImpl_usize_usize(upper_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"upper_bound == checked_arg");
            } else {
                rt::fatal!(V8_Fatal, c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = CmpLEImpl_f64_f64(diff, 0.5);
                rt::check!(_cmp, V8_Fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    let _cmp = CmpEQImpl_i32_usize(0, checked_arg % 2);
                    rt::check!(_cmp, V8_Fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                let _cmp = CmpEQImpl_usize_usize(rt::f64_to_usize(real_arg), checked_arg);
                rt::check!(_cmp, V8_Fatal, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn ClampCompare_i32(
        receiver: Local_Object,
        in_range: bool,
        real_arg: f64,
        checked_arg: i32,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result = Self::ClampCompareCompute_i32(in_range, real_arg, checked_arg);
        result
    }

    pub unsafe fn ClampCompare_i32_plain(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: i32,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::ClampCompare_i32(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn ClampCompare_isize(
        receiver: Local_Object,
        in_range: bool,
        real_arg: f64,
        checked_arg: isize,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result = Self::ClampCompareCompute_isize(in_range, real_arg, checked_arg);
        result
    }

    pub unsafe fn ClampCompare_isize_plain(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: isize,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::ClampCompare_isize(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn ClampCompare_u32(
        receiver: Local_Object,
        in_range: bool,
        real_arg: f64,
        checked_arg: u32,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result = Self::ClampCompareCompute_u32(in_range, real_arg, checked_arg);
        result
    }

    pub unsafe fn ClampCompare_u32_plain(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: u32,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::ClampCompare_u32(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn ClampCompare_usize(
        receiver: Local_Object,
        in_range: bool,
        real_arg: f64,
        checked_arg: usize,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result = Self::ClampCompareCompute_usize(in_range, real_arg, checked_arg);
        result
    }

    pub unsafe fn ClampCompare_usize_plain(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: usize,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::ClampCompare_usize(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn ClampCompareSlowCallback_i32(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo_Value::Length(info) > 2
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            checked_arg_dbl =
                Number::Value(Local_Number::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2).As_Number()));
        }
        let in_range: bool = Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            && Value::BooleanValue(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)), isolate)
            && IsValueInRangeForNumericType_i32_f64(real_arg)
            && IsValueInRangeForNumericType_i32_f64(checked_arg_dbl);
        let mut checked_arg: i32 = i32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_i32(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_i32(in_range, real_arg, checked_arg);
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, result),
            );
        } else {
            let mut clamped: i32 = i32::MAX;
            if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                clamped = 0;
            } else {
                let mut lower_bound: i32 = i32::MIN;
                let mut upper_bound: i32 = i32::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_i32(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_i32(kMaxSafeInteger);
                }
                clamped = rt::f64_to_i32(rt::clamp(real_arg, lower_bound as f64, upper_bound as f64));
            }
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New_i32(isolate, clamped),
            );
        }
    }

    #[inline]
    pub unsafe fn ClampCompareSlowCallback_isize(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo_Value::Length(info) > 2
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            checked_arg_dbl =
                Number::Value(Local_Number::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2).As_Number()));
        }
        let in_range: bool = Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            && Value::BooleanValue(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)), isolate)
            && IsValueInRangeForNumericType_isize_f64(real_arg)
            && IsValueInRangeForNumericType_isize_f64(checked_arg_dbl);
        let mut checked_arg: isize = isize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_isize(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_isize(in_range, real_arg, checked_arg);
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, result),
            );
        } else {
            let mut clamped: isize = isize::MAX;
            if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                clamped = 0;
            } else {
                let mut lower_bound: isize = isize::MIN;
                let mut upper_bound: isize = isize::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_isize(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_isize(kMaxSafeInteger);
                }
                clamped = rt::f64_to_isize(rt::clamp(real_arg, lower_bound as f64, upper_bound as f64));
            }
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, clamped as f64),
            );
        }
    }

    #[inline]
    pub unsafe fn ClampCompareSlowCallback_u32(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo_Value::Length(info) > 2
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            checked_arg_dbl =
                Number::Value(Local_Number::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2).As_Number()));
        }
        let in_range: bool = Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            && Value::BooleanValue(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)), isolate)
            && IsValueInRangeForNumericType_u32_f64(real_arg)
            && IsValueInRangeForNumericType_u32_f64(checked_arg_dbl);
        let mut checked_arg: u32 = u32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_u32(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_u32(in_range, real_arg, checked_arg);
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, result),
            );
        } else {
            let mut clamped: u32 = u32::MAX;
            if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                clamped = 0;
            } else {
                let mut lower_bound: u32 = u32::MIN;
                let mut upper_bound: u32 = u32::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_u32(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_u32(kMaxSafeInteger);
                }
                clamped = rt::f64_to_u32(rt::clamp(real_arg, lower_bound as f64, upper_bound as f64));
            }
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New_u32(isolate, clamped),
            );
        }
    }

    #[inline]
    pub unsafe fn ClampCompareSlowCallback_usize(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo_Value::Length(info) > 1
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            real_arg = Maybe_f64::FromJust(&mut Value::NumberValue(
                Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo_Value::Length(info) > 2
            && Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2)))
        {
            checked_arg_dbl =
                Number::Value(Local_Number::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 2).As_Number()));
        }
        let in_range: bool = Value::IsBoolean(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
            && Value::BooleanValue(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)), isolate)
            && IsValueInRangeForNumericType_usize_f64(real_arg)
            && IsValueInRangeForNumericType_usize_f64(checked_arg_dbl);
        let mut checked_arg: usize = usize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_usize(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_usize(in_range, real_arg, checked_arg);
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, result),
            );
        } else {
            let mut clamped: usize = usize::MAX;
            if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                clamped = 0;
            } else {
                let mut lower_bound: usize = usize::MIN;
                let mut upper_bound: usize = usize::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_usize(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_usize(kMaxSafeInteger);
                }
                clamped = rt::f64_to_usize(rt::clamp(real_arg, lower_bound as f64, upper_bound as f64));
            }
            ReturnValue_Value::Set_Number(
                &mut FunctionCallbackInfo_Value::GetReturnValue(info),
                Number::New(isolate, clamped as f64),
            );
        }
    }

    #[inline]
    pub unsafe fn CheckRestrictedFloat32FastCallback(
        receiver: Local_Object,
        param: f32,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        rt::check!(isfinite(param), V8_Fatal, c"std::isfinite(param)");
    }

    pub unsafe fn CheckRestrictedFloat32FastCallback_plain(p0: usize, p1: f32, p2: *mut FastApiCallbackOptions) {
        Self::CheckRestrictedFloat32FastCallback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn CheckRestrictedFloat64FastCallback(
        receiver: Local_Object,
        param: f64,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        rt::check!(!self_.is_null(), V8_Fatal, c"(self) != nullptr");
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        rt::check!(isfinite_f64(param), V8_Fatal, c"std::isfinite(param)");
    }

    pub unsafe fn CheckRestrictedFloat64FastCallback_plain(p0: usize, p1: f64, p2: *mut FastApiCallbackOptions) {
        Self::CheckRestrictedFloat64FastCallback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn CheckRestrictedFloat32SlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_27(isolate, c"Argument must be a number.".as_ptr() as *const [i8; 27]);
            return;
        }
        let param = Maybe_f64::FromJust(&mut Value::NumberValue(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(isolate),
        )) as f32;
        if !isfinite(param) {
            Isolate::ThrowError_34(isolate, c"Argument must be a finite number.".as_ptr() as *const [i8; 34]);
        }
    }

    #[inline]
    pub unsafe fn CheckRestrictedFloat64SlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_27(isolate, c"Argument must be a number.".as_ptr() as *const [i8; 27]);
            return;
        }
        let param = Maybe_f64::FromJust(&mut Value::NumberValue(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(isolate),
        ));
        if !isfinite_f64(param) {
            Isolate::ThrowError_34(isolate, c"Argument must be a finite number.".as_ptr() as *const [i8; 34]);
        }
    }

    #[inline]
    pub unsafe fn IsFastCApiObjectFastCallback(
        receiver: Local_Object,
        arg: Local_Value,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return false;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if !Value::IsObject(Local_Value::op_arrow(&raw const arg)) {
            return false;
        }
        let object: Local_Object = arg.As_Object();
        if !Self::IsValidApiObject(object) {
            return false;
        }
        let isolate = (*options).isolate;
        let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
        FunctionTemplate::IsLeafTemplateForApiObject(
            Local_FunctionTemplate::op_arrow(&PerIsolateData::GetTestApiObjectCtor(PerIsolateData::Get(isolate))),
            Local_Value::new_Object(object),
        )
    }

    pub unsafe fn IsFastCApiObjectFastCallback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> bool {
        Self::IsFastCApiObjectFastCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn IsFastCApiObjectSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut result: bool = false;
        if FunctionCallbackInfo_Value::Length(info) < 1 {
            Isolate::ThrowError_54(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"is_valid_api_object should be called with an argument".as_ptr() as *const [i8; 54],
            );
            return;
        }
        if Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0))) {
            let object: Local_Object = FunctionCallbackInfo_Value::op_index(info, 0).As_Object();
            if !Self::IsValidApiObject(object) {
                result = false;
            } else {
                result = FunctionTemplate::IsLeafTemplateForApiObject(
                    Local_FunctionTemplate::op_arrow(&PerIsolateData::GetTestApiObjectCtor(PerIsolateData::Get(
                        FunctionCallbackInfo_Value::GetIsolate(info),
                    ))),
                    Local_Value::new_Object(object),
                );
            }
        }
        ReturnValue_Value::Set_bool(&mut FunctionCallbackInfo_Value::GetReturnValue(info), result);
    }

    #[inline]
    pub unsafe fn CallToNumberFastCallback(
        receiver: Local_Object,
        arg: Local_Object,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Number(&mut Value::ToNumber(
            Local_Object::op_arrow(&raw const arg) as *const Value,
            Isolate::GetCurrentContext((*options).isolate),
        ))];
    }

    pub unsafe fn CallToNumberFastCallback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::CallToNumberFastCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn CallToNumberSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo_Value::Length(info) < 1 {
            Isolate::ThrowError_54(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"is_valid_api_object should be called with an argument".as_ptr() as *const [i8; 54],
            );
            return;
        }
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_MaybeLocal_Number(&mut Value::ToNumber(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info)),
        ))];
    }

    #[inline]
    pub unsafe fn TestWasmMemoryFastCallback(
        receiver: Local_Object,
        address: u32,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return false;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if (*v8_flags.p()).fuzzing.to_bool() {
            return true;
        }
        let isolate = Isolate::GetCurrent();
        let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        let mem_string = MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"wasm_memory".as_ptr(),
            new_string_type::kNormal,
            -1,
        ));
        let mut mem = Local_Value::new();
        if !MaybeLocal_Value::ToLocal_Value(
            &Object::Get_Local_Context_Local_Value(
                Local_Object::op_arrow(&raw const receiver),
                context,
                Local_Value::new_String_(mem_string),
            ),
            &raw mut mem,
        ) {
            Isolate::ThrowError_78(
                isolate,
                c"wasm_memory was used when the WebAssembly.Memory was not set on the receiver.".as_ptr()
                    as *const [i8; 78],
            );
            return true;
        }
        if !Value::IsWasmMemoryObject(Local_Value::op_arrow(&raw const mem)) {
            Isolate::ThrowError_57(
                isolate,
                c"wasm_memory property is not a WebAssembly.Memory object.".as_ptr() as *const [i8; 57],
            );
            return true;
        }
        let wasm_memory: Local_WasmMemoryObject = mem.As_WasmMemoryObject();
        let buffer = WasmMemoryObject::GetBuffer(Local_WasmMemoryObject::op_arrow(&raw const wasm_memory));
        if address as usize >= ArrayBufferBase::ByteLength(Local_ArrayBufferBase::op_arrow(&raw const buffer)) {
            Isolate::ThrowError_39(isolate, c"Address out of bounds for Wasm memory.".as_ptr() as *const [i8; 39]);
            return true;
        }
        *(ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&raw const buffer)) as *mut u8)
            .offset(address as isize) = 42;
        true
    }

    pub unsafe fn TestWasmMemoryFastCallback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) -> bool {
        Self::TestWasmMemoryFastCallback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn TestWasmMemorySlowCallback(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        Isolate::ThrowError_32(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"should be unreachable from wasm".as_ptr() as *const [i8; 32],
        );
    }

    #[inline]
    pub unsafe fn AssertIsExternal(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        let value = FunctionCallbackInfo_Value::op_index(info, 0);
        if !Value::IsExternal(Local_Value::op_arrow(&raw const value)) {
            Isolate::ThrowError_25(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get an external.".as_ptr() as *const [i8; 25],
            );
        }
    }

    #[inline]
    pub unsafe fn GetPointerFastCallback(
        receiver: Local_Object,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if (*v8_flags.p()).fuzzing.to_bool() {
            return std::ptr::null_mut::<rt::c_void>();
        }
        self_ as *mut rt::c_void
    }

    pub unsafe fn GetPointerFastCallback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> *mut rt::c_void {
        Self::GetPointerFastCallback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn GetPointerSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if (*v8_flags.p()).fuzzing.to_bool() {
            ReturnValue_Value::Set_Primitive(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Null(isolate));
            return;
        }
        ReturnValue_Value::Set_External(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            External::New(isolate, self_ as *mut rt::c_void, kFastAPIPointerTag),
        );
    }

    #[inline]
    pub unsafe fn GetNullPointerFastCallback(
        receiver: Local_Object,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        std::ptr::null_mut::<rt::c_void>()
    }

    pub unsafe fn GetNullPointerFastCallback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> *mut rt::c_void {
        Self::GetNullPointerFastCallback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn GetNullPointerSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        ReturnValue_Value::Set_Primitive(&mut FunctionCallbackInfo_Value::GetReturnValue(info), Null(isolate));
    }

    #[inline]
    pub unsafe fn PassPointerFastCallback(
        receiver: Local_Object,
        pointer: *mut rt::c_void,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return std::ptr::null_mut::<rt::c_void>();
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        pointer
    }

    pub unsafe fn PassPointerFastCallback_plain(
        p0: usize,
        p1: *mut rt::c_void,
        p2: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        Self::PassPointerFastCallback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn PassPointerSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo_Value::Length(info) != 1 {
            Isolate::ThrowError_43(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Invalid number of arguments, expected one.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let maybe_external: Local_Value = FunctionCallbackInfo_Value::op_index(info, 0).As_Value();
        if Value::IsNull(Local_Value::op_arrow(&raw const maybe_external)) {
            ReturnValue_Value::Set_Value(&mut FunctionCallbackInfo_Value::GetReturnValue(info), maybe_external);
            return;
        }
        if !Value::IsExternal(Local_Value::op_arrow(&raw const maybe_external)) {
            Isolate::ThrowError_25(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get an external.".as_ptr() as *const [i8; 25],
            );
            return;
        }
        let external: Local_External = FunctionCallbackInfo_Value::op_index(info, 0).As_External();
        ReturnValue_Value::Set_External(&mut FunctionCallbackInfo_Value::GetReturnValue(info), external);
    }

    #[inline]
    pub unsafe fn ComparePointersFastCallback(
        receiver: Local_Object,
        pointer_a: *mut rt::c_void,
        pointer_b: *mut rt::c_void,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return false;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        pointer_a == pointer_b
    }

    pub unsafe fn ComparePointersFastCallback_plain(
        p0: usize,
        p1: *mut rt::c_void,
        p2: *mut rt::c_void,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::ComparePointersFastCallback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn ComparePointersSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo_Value::Length(info) != 2 {
            Isolate::ThrowError_43(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo_Value::op_index(info, 0);
        let value_b = FunctionCallbackInfo_Value::op_index(info, 1);
        let mut pointer_a = std::ptr::null_mut::<rt::c_void>();
        if Value::IsNull(Local_Value::op_arrow(&raw const value_a)) {
            pointer_a = std::ptr::null_mut::<rt::c_void>();
        } else if Value::IsExternal(Local_Value::op_arrow(&raw const value_a)) {
            pointer_a = External::Value(Local_External::op_arrow(&value_a.As_External()), kFastAPIPointerTag);
        } else {
            Isolate::ThrowError_44(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get an external as first parameter.".as_ptr() as *const [i8; 44],
            );
            return;
        }
        let mut pointer_b = std::ptr::null_mut::<rt::c_void>();
        if Value::IsNull(Local_Value::op_arrow(&raw const value_b)) {
            pointer_b = std::ptr::null_mut::<rt::c_void>();
        } else if Value::IsExternal(Local_Value::op_arrow(&raw const value_b)) {
            pointer_b = External::Value(Local_External::op_arrow(&value_b.As_External()), kFastAPIPointerTag);
        } else {
            Isolate::ThrowError_45(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get an external as second parameter.".as_ptr() as *const [i8; 45],
            );
            return;
        }
        ReturnValue_Value::Set_bool(&mut FunctionCallbackInfo_Value::GetReturnValue(info), pointer_a == pointer_b);
    }

    #[inline]
    pub unsafe fn sumInt64FastCallback(
        receiver: Local_Object,
        a: isize,
        b: isize,
        options: *mut FastApiCallbackOptions,
    ) -> isize {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        a.wrapping_add(b)
    }

    pub unsafe fn sumInt64FastCallback_plain(
        p0: usize,
        p1: isize,
        p2: isize,
        p3: *mut FastApiCallbackOptions,
    ) -> isize {
        Self::sumInt64FastCallback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn Convert_isize(value: f64, out_result: *mut isize) -> bool {
        if !IsValueInRangeForNumericType_isize_f64(value) {
            return false;
        }
        *out_result = rt::f64_to_isize(value);
        true
    }

    #[inline]
    pub unsafe fn Convert_usize(value: f64, out_result: *mut usize) -> bool {
        if !IsValueInRangeForNumericType_usize_f64(value) {
            return false;
        }
        *out_result = rt::f64_to_usize(value);
        true
    }

    #[inline]
    pub unsafe fn sumInt64AsNumberSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo_Value::Length(info) != 2 {
            Isolate::ThrowError_43(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo_Value::op_index(info, 0);
        let value_b = FunctionCallbackInfo_Value::op_index(info, 1);
        if !Value::IsNumber(Local_Value::op_arrow(&raw const value_a)) {
            Isolate::ThrowError_41(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a number as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        }
        let mut a: isize = 0;
        if !Self::Convert_isize(Number::Value(Local_Number::op_arrow(&value_a.As_Number())), &raw mut a) {
            Isolate::ThrowError_38(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"First number is out of int64_t range.".as_ptr() as *const [i8; 38],
            );
            return;
        }
        if !Value::IsNumber(Local_Value::op_arrow(&raw const value_b)) {
            Isolate::ThrowError_42(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a number as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        let mut b: isize = 0;
        if !Self::Convert_isize(Number::Value(Local_Number::op_arrow(&value_b.As_Number())), &raw mut b) {
            Isolate::ThrowError_39(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Second number is out of int64_t range.".as_ptr() as *const [i8; 39],
            );
            return;
        }
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New(isolate, a.wrapping_add(b) as f64),
        );
    }

    #[inline]
    pub unsafe fn sumInt64AsBigIntSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo_Value::Length(info) != 2 {
            Isolate::ThrowError_43(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo_Value::op_index(info, 0);
        let value_b = FunctionCallbackInfo_Value::op_index(info, 1);
        let mut a: isize = 0;
        if Value::IsBigInt(Local_Value::op_arrow(&raw const value_a)) {
            a = BigInt::Int64Value(Local_BigInt::op_arrow(&value_a.As_BigInt()), std::ptr::null_mut::<bool>());
        } else {
            Isolate::ThrowError_41(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a BigInt as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        }
        let mut b: isize = 0;
        if Value::IsBigInt(Local_Value::op_arrow(&raw const value_b)) {
            b = BigInt::Int64Value(Local_BigInt::op_arrow(&value_b.As_BigInt()), std::ptr::null_mut::<bool>());
        } else {
            Isolate::ThrowError_42(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a BigInt as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        ReturnValue_Value::Set_BigInt(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            BigInt::New(isolate, a.wrapping_add(b)),
        );
    }

    #[inline]
    pub unsafe fn sumUint64FastCallback(
        receiver: Local_Object,
        a: usize,
        b: usize,
        options: *mut FastApiCallbackOptions,
    ) -> usize {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _cmp = CmpGTImpl_i32_i32((*self_).fast_call_count_, 0);
        rt::check!(_cmp, V8_Fatal, c"self->fast_call_count_ > 0");
        a.wrapping_add(b)
    }

    pub unsafe fn sumUint64FastCallback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) -> usize {
        Self::sumUint64FastCallback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn sumUint64AsNumberSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo_Value::Length(info) != 2 {
            Isolate::ThrowError_43(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo_Value::op_index(info, 0);
        let value_b = FunctionCallbackInfo_Value::op_index(info, 1);
        if !Value::IsNumber(Local_Value::op_arrow(&raw const value_a)) {
            Isolate::ThrowError_41(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a number as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        }
        let mut a: usize = 0;
        if !Self::Convert_usize(Number::Value(Local_Number::op_arrow(&value_a.As_Number())), &raw mut a) {
            Isolate::ThrowError_39(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"First number is out of uint64_t range.".as_ptr() as *const [i8; 39],
            );
            return;
        }
        if !Value::IsNumber(Local_Value::op_arrow(&raw const value_b)) {
            Isolate::ThrowError_42(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a number as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        let mut b: usize = 0;
        if !Self::Convert_usize(Number::Value(Local_Number::op_arrow(&value_b.As_Number())), &raw mut b) {
            Isolate::ThrowError_40(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Second number is out of uint64_t range.".as_ptr() as *const [i8; 40],
            );
            return;
        }
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New(isolate, a.wrapping_add(b) as f64),
        );
    }

    #[inline]
    pub unsafe fn sumUint64AsBigIntSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo_Value::Length(info) != 2 {
            Isolate::ThrowError_43(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo_Value::op_index(info, 0);
        let value_b = FunctionCallbackInfo_Value::op_index(info, 1);
        let mut a: usize = 0;
        if Value::IsBigInt(Local_Value::op_arrow(&raw const value_a)) {
            a = BigInt::Uint64Value(Local_BigInt::op_arrow(&value_a.As_BigInt()), std::ptr::null_mut::<bool>());
        } else {
            Isolate::ThrowError_41(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a BigInt as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        }
        let mut b: usize = 0;
        if Value::IsBigInt(Local_Value::op_arrow(&raw const value_b)) {
            b = BigInt::Uint64Value(Local_BigInt::op_arrow(&value_b.As_BigInt()), std::ptr::null_mut::<bool>());
        } else {
            Isolate::ThrowError_42(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"Did not get a BigInt as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        ReturnValue_Value::Set_BigInt(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            BigInt::NewFromUnsigned(isolate, a.wrapping_add(b)),
        );
    }

    #[inline]
    pub unsafe fn AttributeGetterSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        ReturnValue_Value::Set_i32(&mut FunctionCallbackInfo_Value::GetReturnValue(info), (*self_).attribute_value_);
    }

    #[inline]
    pub unsafe fn AttributeGetterFastCallback(receiver: Local_Object, options: *mut FastApiCallbackOptions) -> i32 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        (*self_).attribute_value_
    }

    pub unsafe fn AttributeGetterFastCallback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> i32 {
        Self::AttributeGetterFastCallback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn AttributeSetterSlowCallback(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo_Value::Length(info) < 1
            || !Value::IsNumber(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_47(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"The attribute requires a number as a new value".as_ptr() as *const [i8; 47],
            );
            return;
        }
        let double_val = Maybe_f64::FromJust(&mut Value::NumberValue(
            Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)),
            Isolate::GetCurrentContext(FunctionCallbackInfo_Value::GetIsolate(info)),
        ));
        if !IsValueInRangeForNumericType_i32_f64(double_val) {
            Isolate::ThrowError_49(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"New value of attribute is not within int32 range".as_ptr() as *const [i8; 49],
            );
            return;
        }
        (*self_).attribute_value_ = rt::f64_to_i32(double_val);
    }

    #[inline]
    pub unsafe fn AttributeSetterFastCallback(
        receiver: Local_Object,
        value: i32,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_64(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        (*self_).attribute_value_ = value;
    }

    pub unsafe fn AttributeSetterFastCallback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::AttributeSetterFastCallback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn FastCallCount(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New_i32(FunctionCallbackInfo_Value::GetIsolate(info), (*self_).fast_call_count()),
        );
    }

    #[inline]
    pub unsafe fn SlowCallCount(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        ReturnValue_Value::Set_Number(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Number::New_i32(FunctionCallbackInfo_Value::GetIsolate(info), (*self_).slow_call_count()),
        );
    }

    #[inline]
    pub unsafe fn ResetCounts(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        Self::reset_counts(self_);
        ReturnValue_Value::Set_Primitive(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            Undefined(FunctionCallbackInfo_Value::GetIsolate(info)),
        );
    }

    #[inline]
    pub unsafe fn SupportsFPParams(info: *const FunctionCallbackInfo_Value) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo_Value::This(info));
        if self_.is_null() {
            Isolate::ThrowError_64(
                FunctionCallbackInfo_Value::GetIsolate(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        ReturnValue_Value::Set_bool(
            &mut FunctionCallbackInfo_Value::GetReturnValue(info),
            (*self_).supports_fp_params_,
        );
    }

    #[inline]
    pub unsafe fn fast_call_count(self) -> i32 { self.fast_call_count_ }

    #[inline]
    pub unsafe fn slow_call_count(self) -> i32 { self.slow_call_count_ }

    #[inline]
    pub unsafe fn reset_counts(this: *mut Self) {
        (*this).fast_call_count_ = 0;
        (*this).slow_call_count_ = 0;
    }

    pub const kV8WrapperObjectIndex: i32 = 1;

    #[inline]
    pub unsafe fn IsValidApiObject(object: Local_Object) -> bool {
        if Value::IsInt32(Local_Object::op_arrow(&raw const object) as *const Value) {
            return false;
        }
        let instance_type =
            Internals::GetInstanceType(ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(&raw const object)));
        IsInRange_i32_i32(
            instance_type,
            crate::instance_types::api::kFirstJSApiObjectType,
            crate::instance_types::api::kLastJSApiObjectType,
        ) || instance_type == crate::instance_types::api::kJSSpecialApiObjectType
    }

    #[inline]
    pub unsafe fn UnwrapObject(object: Local_Object) -> *mut Self {
        if !Self::IsValidApiObject(object) {
            return std::ptr::null_mut::<Self>();
        }
        if Object::InternalFieldCount(Local_Object::op_arrow(&raw const object)) <= Self::kV8WrapperObjectIndex {
            return std::ptr::null_mut::<Self>();
        }
        let wrapped = Object::GetAlignedPointerFromInternalField(
            Local_Object::op_arrow(&raw const object),
            Self::kV8WrapperObjectIndex,
            kFastCApiTag,
        ) as *mut Self;
        rt::check!(!wrapped.is_null(), V8_Fatal, c"(wrapped) != nullptr");
        wrapped
    }
}

// The object is statically initialized for simplicity, typically the embedder
// will take care of managing their C++ objects lifetime.
rt::thread_local! { pub static kFastCApiObject: FastCApiObject = FastCApiObject { fast_call_count_: 0, slow_call_count_: 0, attribute_value_: 0, supports_fp_params_: true }; }

impl FastCApiObject {
    // static
    pub unsafe fn instance() -> *mut Self { kFastCApiObject.p() }
}

pub unsafe fn CreateFastCAPIObject(info: *const FunctionCallbackInfo_Value) {
    if !FunctionCallbackInfo_Value::IsConstructCall(info) {
        Isolate::ThrowError_46(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"FastCAPI helper must be constructed with new.".as_ptr() as *const [i8; 46],
        );
        return;
    }
    let api_object = FunctionCallbackInfo_Value::This(info);
    Object::SetAlignedPointerInInternalField(
        Local_Object::op_arrow(&raw const api_object),
        FastCApiObject::kV8WrapperObjectIndex,
        kFastCApiObject.p() as *mut rt::c_void,
        kFastCApiTag,
    );
    Object::SetAccessorProperty(
        Local_Object::op_arrow(&raw const api_object),
        Local_Name::new_String_(String_::NewFromUtf8Literal_19(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"supports_fp_params".as_ptr() as *const [i8; 19],
            new_string_type::kNormal,
        )),
        MaybeLocal_Function::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local_FunctionTemplate::op_arrow(&FunctionTemplate::New(
                FunctionCallbackInfo_Value::GetIsolate(info),
                Some(FastCApiObject::SupportsFPParams),
                Local_Data::new(),
                Local_Signature::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            MaybeLocal_Context::ToLocalChecked(&mut Object::GetCreationContext_Isolate_ptr(
                Local_Object::op_arrow(&raw const api_object),
                FunctionCallbackInfo_Value::GetIsolate(info),
            )),
        )),
        Local_Function::new(),
        None_,
    );
}

impl Shell {
    pub unsafe fn CreateTestFastCApiTemplate(isolate: *mut Isolate) -> Local_FunctionTemplate {
        let api_obj_ctor = FunctionTemplate::New(
            isolate,
            Some(CreateFastCAPIObject),
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        PerIsolateData::SetTestApiObjectCtor(PerIsolateData::Get(isolate), api_obj_ctor);
        let signature = Signature::New(isolate, api_obj_ctor);
        if Shell_CreateTestFastCApiTemplate_throw_no_fallback_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_throw_no_fallback_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_69af6(
                    Some(FastCApiObject::ThrowNoFallbackFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_throw_no_fallback_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"throw_no_fallback".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ThrowFallbackSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_throw_no_fallback_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_copy_str_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_copy_str_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_1aeb8(
                    Some(FastCApiObject::CopyStringFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_copy_str_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"copy_string".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CopyStringSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_copy_str_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c0fa6(
                    Some(FastCApiObject::AddAllFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_fast_setter_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_fast_setter.p() = CFunction::v8_Make_fn_fn_Int64Representation_405_161ef(
                Some(FastCApiObject::AttributeSetterFastCallback_plain),
                c_function_info_int64_representation::kNumber,
            );
            Shell_CreateTestFastCApiTemplate_fast_setter_guard.end();
        }
        if Shell_CreateTestFastCApiTemplate_fast_getter_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_fast_getter.p() = CFunction::v8_Make_fn_fn_Int64Representation_405_5e907(
                Some(FastCApiObject::AttributeGetterFastCallback_plain),
                c_function_info_int64_representation::kNumber,
            );
            Shell_CreateTestFastCApiTemplate_fast_getter_guard.end();
        }
        Template::SetAccessorProperty(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            Local_Name::new_String_(MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"fast_attribute".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AttributeGetterSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_fast_getter.p(),
                0,
                0,
                0,
            ),
            FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AttributeSetterSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_fast_setter.p(),
                0,
                0,
                0,
            ),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_seq_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_seq_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_16bdd(
                    Some(FastCApiObject::AddAllSequenceFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_seq_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_sequence".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllSequenceSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_seq_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_uint8_typed_array_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_uint8_typed_array_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c3478(
                    Some(FastCApiObject::AddAllTypedArrayFastCallback_u8_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_uint8_typed_array_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_uint8_typed_array".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_uint8_typed_array_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_int32_typed_array_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_int32_typed_array_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c3478(
                    Some(FastCApiObject::AddAllTypedArrayFastCallback_i32_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_int32_typed_array_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_int32_typed_array".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_int32_typed_array_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_int64_typed_array_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_int64_typed_array_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c3478(
                    Some(FastCApiObject::AddAllTypedArrayFastCallback_isize_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_int64_typed_array_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_int64_typed_array".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_int64_typed_array_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_uint64_typed_array_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_uint64_typed_array_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c3478(
                    Some(FastCApiObject::AddAllTypedArrayFastCallback_usize_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_uint64_typed_array_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_uint64_typed_array".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_uint64_typed_array_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_uint32_typed_array_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_uint32_typed_array_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c3478(
                    Some(FastCApiObject::AddAllTypedArrayFastCallback_u32_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_uint32_typed_array_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_uint32_typed_array".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_uint32_typed_array_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_float32_typed_array_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_float32_typed_array_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c3478(
                    Some(FastCApiObject::AddAllTypedArrayFastCallback_f32_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_float32_typed_array_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_float32_typed_array".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_float32_typed_array_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_no_options_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_no_options_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_39457(
                    Some(FastCApiObject::AddAllFastCallbackNoOptions_plain),
                    c_function_info_int64_representation::kBigInt,
                );
            Shell_CreateTestFastCApiTemplate_add_all_no_options_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_no_options".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_no_options_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_float64_typed_array_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_float64_typed_array_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c3478(
                    Some(FastCApiObject::AddAllTypedArrayFastCallback_f64_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_float64_typed_array_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_float64_typed_array".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_float64_typed_array_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_overloads_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_overloads.start() = [
                *Shell_CreateTestFastCApiTemplate_add_all_seq_c_func.p(),
                *Shell_CreateTestFastCApiTemplate_add_all_no_options_c_func.p(),
            ];
            Shell_CreateTestFastCApiTemplate_add_all_overloads_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_overload".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::NewWithCFunctionOverloads(
                isolate,
                Some(FastCApiObject::AddAllSequenceSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                &span_const_CFunction::new_const_CFunction_ptr(
                    Shell_CreateTestFastCApiTemplate_add_all_overloads.p() as *const CFunction,
                    2,
                ),
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_32bit_int_8args_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_32bit_int_8args_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_1e05d(
                    Some(FastCApiObject::AddAll32BitIntFastCallback_8Args_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_32bit_int_8args_c_func_guard.end();
        }
        if Shell_CreateTestFastCApiTemplate_add_all_32bit_int_6args_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_32bit_int_6args_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_b9bc4(
                    Some(FastCApiObject::AddAll32BitIntFastCallback_6Args_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_32bit_int_6args_c_func_guard.end();
        }
        if Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_d96de(
                    Some(FastCApiObject::AddAll32BitIntFastCallback_5Args_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_c_func_guard.end();
        }
        if Shell_CreateTestFastCApiTemplate_c_function_overloads_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_c_function_overloads.start() = [
                *Shell_CreateTestFastCApiTemplate_add_all_32bit_int_6args_c_func.p(),
                *Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_c_func.p(),
            ];
            Shell_CreateTestFastCApiTemplate_c_function_overloads_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"overloaded_add_all_32bit_int".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::NewWithCFunctionOverloads(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                &span_const_CFunction::new_const_CFunction_ptr(
                    Shell_CreateTestFastCApiTemplate_c_function_overloads.p() as *const CFunction,
                    2,
                ),
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"overloaded_add_all_8args".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_32bit_int_8args_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"overloaded_add_all_32bit_int_no_sig".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::NewWithCFunctionOverloads(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                &span_const_CFunction::new_const_CFunction_ptr(
                    Shell_CreateTestFastCApiTemplate_c_function_overloads.p() as *const CFunction,
                    2,
                ),
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_32bit_int_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_32bit_int_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_82c81(
                    Some(FastCApiObject::Add32BitIntFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_32bit_int_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_32bit_int".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::Add32BitIntSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_32bit_int_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_annotate_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_annotate_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_6f3dd(
                    Some(FastCApiObject::AddAllAnnotateFastCallback_2_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_add_all_annotate_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_annotate_enforce_range".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllAnnotateSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_annotate_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func.p() =
                CFunctionBuilderWithFunction_247d::Build_0(&mut CFunctionBuilderWithFunction_cbf0::Arg_2_2(
                    &mut CFunctionBuilder::Fn__bool_3fa1(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::EnforceRangeCompare_i32_plain),
                    ),
                ));
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_i32".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_i32),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func.p() =
                CFunctionBuilderWithFunction_d515::Build_0(&mut CFunctionBuilderWithFunction_d5dc::Arg_2_2(
                    &mut CFunctionBuilder::Fn__bool_543d(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::EnforceRangeCompare_u32_plain),
                    ),
                ));
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_u32".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_u32),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func.p() =
                CFunctionBuilderWithFunction_5546::Build_0(&mut CFunctionBuilderWithFunction_eb13::Arg_2_2(
                    &mut CFunctionBuilder::Fn__bool_f807(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::EnforceRangeCompare_isize_plain),
                    ),
                ));
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_i64".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_isize),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func.p() =
                CFunctionBuilderWithFunction_d03b::Build_0(&mut CFunctionBuilderWithFunction_1bf2::Arg_2_2(
                    &mut CFunctionBuilder::Fn__bool_c426(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::EnforceRangeCompare_usize_plain),
                    ),
                ));
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_u64".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_usize),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func.p() = CFunctionBuilderWithFunction_230c::Build_0(
                &mut CFunctionBuilderWithFunction_4a85::Arg_3_4(&mut CFunctionBuilder::Fn__f64_Local_Object_0ce1(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::ClampCompare_i32_plain),
                )),
            );
            Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_i32".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_i32),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func.p() = CFunctionBuilderWithFunction_1297::Build_0(
                &mut CFunctionBuilderWithFunction_ddef::Arg_3_4(&mut CFunctionBuilder::Fn__f64_Local_Object_0891(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::ClampCompare_u32_plain),
                )),
            );
            Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_u32".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_u32),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func.p() = CFunctionBuilderWithFunction_c9a9::Build_0(
                &mut CFunctionBuilderWithFunction_c01c::Arg_3_4(&mut CFunctionBuilder::Fn__f64_Local_Object_687d(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::ClampCompare_isize_plain),
                )),
            );
            Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_i64".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_isize),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func.p() = CFunctionBuilderWithFunction_0410::Build_0(
                &mut CFunctionBuilderWithFunction_2ecd::Arg_3_4(&mut CFunctionBuilder::Fn__f64_Local_Object_cf0f(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::ClampCompare_usize_plain),
                )),
            );
            Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_u64".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_usize),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func.p() =
                CFunctionBuilderWithFunction_06cc::Build_0(&mut CFunctionBuilderWithFunction_3f67::Arg_1_8(
                    &mut CFunctionBuilder::Fn__void_6114(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::CheckRestrictedFloat32FastCallback_plain),
                    ),
                ));
            Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"check_restricted_float32".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CheckRestrictedFloat32SlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func.p() =
                CFunctionBuilderWithFunction_48db::Build_0(&mut CFunctionBuilderWithFunction_d2c8::Arg_1_8(
                    &mut CFunctionBuilder::Fn__void_6149(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::CheckRestrictedFloat64FastCallback_plain),
                    ),
                ));
            Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"check_restricted_float64".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CheckRestrictedFloat64SlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_is_valid_api_object_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_is_valid_api_object_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_e2d6b(
                    Some(FastCApiObject::IsFastCApiObjectFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_is_valid_api_object_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"is_fast_c_api_object".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::IsFastCApiObjectSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_is_valid_api_object_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_call_to_number_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_call_to_number_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_aaa48(
                    Some(FastCApiObject::CallToNumberFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_call_to_number_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"call_to_number".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CallToNumberSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_call_to_number_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_test_wasm_memory_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_test_wasm_memory_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_0a2c2(
                    Some(FastCApiObject::TestWasmMemoryFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_test_wasm_memory_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"test_wasm_memory".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::TestWasmMemorySlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                Local_Signature::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_test_wasm_memory_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"assert_is_external".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AssertIsExternal),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_get_pointer_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_get_pointer_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_9c036(
                    Some(FastCApiObject::GetPointerFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_get_pointer_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"get_pointer".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::GetPointerSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_get_pointer_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_get_null_pointer_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_get_null_pointer_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_9c036(
                    Some(FastCApiObject::GetNullPointerFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_get_null_pointer_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"get_null_pointer".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::GetNullPointerSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_get_null_pointer_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_pass_pointer_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_pass_pointer_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_c20b8(
                    Some(FastCApiObject::PassPointerFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_pass_pointer_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"pass_pointer".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::PassPointerSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_pass_pointer_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_compare_pointers_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_compare_pointers_c_func.p() =
                CFunction::v8_Make_fn_fn_Int64Representation_405_f92c0(
                    Some(FastCApiObject::ComparePointersFastCallback_plain),
                    c_function_info_int64_representation::kNumber,
                );
            Shell_CreateTestFastCApiTemplate_compare_pointers_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"compare_pointers".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ComparePointersSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_compare_pointers_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_sum_int64_as_number_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_sum_int64_as_number_c_func.p() =
                CFunctionBuilderWithFunction_d59b::Build_0(&mut CFunctionBuilder::Fn__isize_5e02(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::sumInt64FastCallback_plain),
                ));
            Shell_CreateTestFastCApiTemplate_sum_int64_as_number_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_int64_as_number".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumInt64AsNumberSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_sum_int64_as_number_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_sum_int64_as_bigint_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_sum_int64_as_bigint_c_func.p() =
                CFunctionBuilderWithFunction_d59b::Build_1(&mut CFunctionBuilder::Fn__isize_5e02(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::sumInt64FastCallback_plain),
                ));
            Shell_CreateTestFastCApiTemplate_sum_int64_as_bigint_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_int64_as_bigint".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumInt64AsBigIntSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_sum_int64_as_bigint_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_sum_uint64_as_number_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_sum_uint64_as_number_c_func.p() =
                CFunctionBuilderWithFunction_7f96::Build_0(&mut CFunctionBuilder::Fn__usize_d753(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::sumUint64FastCallback_plain),
                ));
            Shell_CreateTestFastCApiTemplate_sum_uint64_as_number_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_uint64_as_number".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumUint64AsNumberSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_sum_uint64_as_number_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_sum_uint64_as_bigint_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_sum_uint64_as_bigint_c_func.p() =
                CFunctionBuilderWithFunction_7f96::Build_1(&mut CFunctionBuilder::Fn__usize_d753(
                    &mut CFunctionBuilder::new(),
                    Some(FastCApiObject::sumUint64FastCallback_plain),
                ));
            Shell_CreateTestFastCApiTemplate_sum_uint64_as_bigint_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_uint64_as_bigint".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumUint64AsBigIntSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                Shell_CreateTestFastCApiTemplate_sum_uint64_as_bigint_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"fast_call_count".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::FastCallCount),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasNoSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"slow_call_count".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::SlowCallCount),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasNoSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"reset_counts".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ResetCounts),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            None_,
        );
        if Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func.p() =
                CFunctionBuilderWithFunction_00e1::Build_0(&mut CFunctionBuilderWithFunction_61ba::Arg_5_2(
                    &mut CFunctionBuilderWithFunction_3e84::Arg_3_2(&mut CFunctionBuilder::Fn__i32_Local_Object_efc9(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::AddAll32BitIntFastCallback_5Args_plain),
                    )),
                ));
            Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::PrototypeTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_5args_enforce_range".as_ptr(),
            Local_Data::new_FunctionTemplate(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local_Data::new_Value(Local_Value::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasNoSideEffect,
                Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func.p(),
                0,
                0,
                0,
            )),
            None_,
        );
        ObjectTemplate::SetInternalFieldCount(
            Local_ObjectTemplate::op_arrow(&FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(
                &raw const api_obj_ctor,
            ))),
            FastCApiObject::kV8WrapperObjectIndex + 1,
        );
        api_obj_ctor
    }
}

pub static Shell_CreateTestFastCApiTemplate_throw_no_fallback_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_throw_no_fallback_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_copy_str_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_copy_str_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_fast_setter: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_fast_setter_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_fast_getter: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_fast_getter_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_seq_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_seq_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_uint8_typed_array_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_uint8_typed_array_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_int32_typed_array_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_int32_typed_array_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_int64_typed_array_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_int64_typed_array_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_uint64_typed_array_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_uint64_typed_array_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_uint32_typed_array_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_uint32_typed_array_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_float32_typed_array_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_float32_typed_array_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_no_options_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_no_options_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_float64_typed_array_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_float64_typed_array_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_overloads: rt::Late<[CFunction; 2]> = rt::Late::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_overloads_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_8args_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_8args_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_6args_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_6args_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_c_function_overloads: rt::Late<[CFunction; 2]> = rt::Late::zeroed();

pub static Shell_CreateTestFastCApiTemplate_c_function_overloads_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_32bit_int_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_32bit_int_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_annotate_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_annotate_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_is_valid_api_object_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_is_valid_api_object_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_call_to_number_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_call_to_number_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_test_wasm_memory_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_test_wasm_memory_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_get_pointer_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_get_pointer_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_get_null_pointer_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_get_null_pointer_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_pass_pointer_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_pass_pointer_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_compare_pointers_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_compare_pointers_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_sum_int64_as_number_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_sum_int64_as_number_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_sum_int64_as_bigint_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_sum_int64_as_bigint_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_sum_uint64_as_number_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_sum_uint64_as_number_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_sum_uint64_as_bigint_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_sum_uint64_as_bigint_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func: rt::Global<CFunction> =
    rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func_guard: rt::StaticGuard =
    rt::StaticGuard::new();

pub unsafe fn CreateLeafInterfaceObject(info: *const FunctionCallbackInfo_Value) {
    if !FunctionCallbackInfo_Value::IsConstructCall(info) {
        Isolate::ThrowError_55(
            FunctionCallbackInfo_Value::GetIsolate(info),
            c"LeafInterfaceType helper must be constructed with new.".as_ptr() as *const [i8; 55],
        );
    }
}

impl Shell {
    pub unsafe fn CreateLeafInterfaceTypeTemplate(isolate: *mut Isolate) -> Local_FunctionTemplate {
        let leaf_object_ctor = FunctionTemplate::New(
            isolate,
            Some(CreateLeafInterfaceObject),
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local_FunctionTemplate::op_arrow(&raw const leaf_object_ctor),
            String_::NewFromUtf8Literal_18(
                isolate,
                c"LeafInterfaceType".as_ptr() as *const [i8; 18],
                new_string_type::kNormal,
            ),
        );
        leaf_object_ctor
    }
}

pub unsafe fn D8InterceptCallback_plain(p0: usize, p1: *const PropertyCallbackInfo_Value) -> Intercepted {
    D8InterceptCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn D8InterceptCallback(property: Local_Name, info: *const PropertyCallbackInfo_Value) -> Intercepted {
    let isolate = PropertyCallbackInfo_Value::GetIsolate(info);
    let data: Local_Value = PropertyCallbackInfo_Value::DataV2(info).As_Value();
    if !Value::IsFunction(Local_Value::op_arrow(&raw const data)) {
        Isolate::ThrowError_40(isolate, c"Interceptor callback must be a function".as_ptr() as *const [i8; 40]);
        return intercepted::kYes;
    }
    let context = Isolate::GetCurrentContext(isolate);
    let fn_: Local_Function = data.As_Function();
    let mut argv: [Local_Value; 1] = [Local_Value::new_Name(property)];
    let mut ret_ = Local_Value::new();
    if MaybeLocal_Value::ToLocal_Value(
        &Function::Call(
            Local_Function::op_arrow(&raw const fn_),
            context,
            Local_Value::new_Object(PropertyCallbackInfo_Value::Holder(info)),
            1,
            &raw mut argv as *mut Local_Value,
        ),
        &raw mut ret_,
    ) {
        ReturnValue_Value::Set_Value(&mut PropertyCallbackInfo_Value::GetReturnValue(info), ret_);
    }
    // TODO(leszeks): Add a mechanism to allow not intercepting.
    intercepted::kYes
}

pub type AccessPolicy = usize;
pub mod access_policy {
    pub const kDeny: usize = 0;
    pub const kAllow: usize = 1;
    pub const kSameContext: usize = 2;
    pub const kSecurityToken: usize = 3;
}

pub unsafe fn ParseAccessPolicy(isolate: *mut Isolate, val: Local_Value, policy: *mut AccessPolicy) -> bool {
    if Value::IsBoolean(Local_Value::op_arrow(&raw const val)) {
        *policy = if Value::BooleanValue(Local_Value::op_arrow(&raw const val), isolate) {
            access_policy::kAllow
        } else {
            access_policy::kDeny
        };
        return true;
    }
    if Value::IsString(Local_Value::op_arrow(&raw const val)) {
        rt::local!(str_, String__Utf8Value);
        String__Utf8Value::ctor(str_, isolate, val);
        let _str = rt::guard(str_);
        if strcmp(String__Utf8Value::op_deref(str_), c"same-context".as_ptr()) == 0 {
            *policy = access_policy::kSameContext;
            return true;
        }
        if strcmp(String__Utf8Value::op_deref(str_), c"security-token".as_ptr()) == 0 {
            *policy = access_policy::kSecurityToken;
            return true;
        }
    }
    Isolate::ThrowError_81(
        isolate,
        c"Invalid access policy: expected true, false, \"same-context\", or \"security-token\"".as_ptr()
            as *const [i8; 81],
    );
    false
}

pub unsafe fn D8AccessCheck(
    accessing_context: Local_Context,
    accessed_object: Local_Object,
    data: Local_Value,
) -> bool {
    if Object::InternalFieldCount(Local_Object::op_arrow(&raw const accessed_object)) == 0 {
        return true;
    }
    let policy = Object::GetAlignedPointerFromInternalField(
        Local_Object::op_arrow(&raw const accessed_object),
        0,
        kEmbedderDataTypeTagDefault,
    ) as AccessPolicy;
    match policy {
        access_policy::kAllow => return true,
        access_policy::kDeny => return false,
        access_policy::kSameContext => {
            let isolate = Isolate::GetCurrent();
            let mut creation_context = Local_Context::new();
            if MaybeLocal_Context::ToLocal_Context(
                &Object::GetCreationContext_Isolate_ptr(Local_Object::op_arrow(&raw const accessed_object), isolate),
                &raw mut creation_context,
            ) {
                return Local_Context::op_eq_Context(&raw const accessing_context, &raw const creation_context);
            }
            return false;
        }
        access_policy::kSecurityToken => {
            let isolate = Isolate::GetCurrent();
            let mut creation_context = Local_Context::new();
            if MaybeLocal_Context::ToLocal_Context(
                &Object::GetCreationContext_Isolate_ptr(Local_Object::op_arrow(&raw const accessed_object), isolate),
                &raw mut creation_context,
            ) {
                return Value::StrictEquals(
                    Local_Value::op_arrow(&Context::GetSecurityToken(Local_Context::op_arrow(
                        &raw const accessing_context,
                    ))),
                    Context::GetSecurityToken(Local_Context::op_arrow(&raw const creation_context)),
                );
            }
            return false;
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn D8AccessCheck_plain(p0: usize, p1: usize, p2: usize) -> bool {
    D8AccessCheck(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

impl Shell {
    pub unsafe fn CreateInterceptorObject(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if FunctionCallbackInfo_Value::Length(info) == 0
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_49(
                isolate,
                c"Usage: d8.test.createInterceptorObject(function)".as_ptr() as *const [i8; 49],
            );
            return;
        }
        let context = Isolate::GetCurrentContext(isolate);
        let ctor = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const ctor));
        ObjectTemplate::SetHandler(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            &NamedPropertyHandlerConfiguration::new(
                Some(D8InterceptCallback_plain),
                None,
                None,
                None,
                None,
                Local_Data::new_Value(FunctionCallbackInfo_Value::op_index(info, 0)),
                property_handler_flags::kNone,
            ),
        );
        let mut fn_ = Local_Function::new();
        if !MaybeLocal_Function::ToLocal_Function(
            &FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local_Object::new();
        if !MaybeLocal_Object::ToLocal_Object(
            &Function::NewInstance(Local_Function::op_arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        ReturnValue_Value::Set_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), instance);
    }

    pub unsafe fn CreateAccessCheckedObject(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if FunctionCallbackInfo_Value::Length(info) == 0 {
            Isolate::ThrowError_49(
                isolate,
                c"Usage: d8.test.createAccessCheckedObject(policy)".as_ptr() as *const [i8; 49],
            );
            return;
        }
        let mut policy: AccessPolicy = 0;
        if !ParseAccessPolicy(isolate, FunctionCallbackInfo_Value::op_index(info, 0), &raw mut policy) {
            return;
        }
        let context = Isolate::GetCurrentContext(isolate);
        let ctor = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const ctor));
        ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(&raw const templ), 1);
        ObjectTemplate::SetAccessCheckCallback(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            Some(D8AccessCheck_plain),
            Local_Value::new(),
        );
        let mut fn_ = Local_Function::new();
        if !MaybeLocal_Function::ToLocal_Function(
            &FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local_Object::new();
        if !MaybeLocal_Object::ToLocal_Object(
            &Function::NewInstance(Local_Function::op_arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        Object::SetAlignedPointerInInternalField(
            Local_Object::op_arrow(&raw const instance),
            0,
            policy as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        ReturnValue_Value::Set_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), instance);
    }

    pub unsafe fn CreateAccessCheckedInterceptorObject(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if FunctionCallbackInfo_Value::Length(info) < 2
            || !Value::IsFunction(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 1)))
        {
            Isolate::ThrowError_70(
                isolate,
                c"Usage: d8.test.createAccessCheckedInterceptorObject(policy, function)".as_ptr() as *const [i8; 70],
            );
            return;
        }
        let mut policy: AccessPolicy = 0;
        if !ParseAccessPolicy(isolate, FunctionCallbackInfo_Value::op_index(info, 0), &raw mut policy) {
            return;
        }
        let context = Isolate::GetCurrentContext(isolate);
        let ctor = FunctionTemplate::New(
            isolate,
            None,
            Local_Data::new(),
            Local_Signature::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::InstanceTemplate(Local_FunctionTemplate::op_arrow(&raw const ctor));
        ObjectTemplate::SetInternalFieldCount(Local_ObjectTemplate::op_arrow(&raw const templ), 1);
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local_ObjectTemplate::op_arrow(&raw const templ),
            Some(D8AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(D8InterceptCallback_plain),
                None,
                None,
                None,
                None,
                Local_Data::new_Value(FunctionCallbackInfo_Value::op_index(info, 1)),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local_Data::new(),
                property_handler_flags::kNone,
            ),
            Local_Value::new(),
        );
        let mut fn_ = Local_Function::new();
        if !MaybeLocal_Function::ToLocal_Function(
            &FunctionTemplate::GetFunction(Local_FunctionTemplate::op_arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local_Object::new();
        if !MaybeLocal_Object::ToLocal_Object(
            &Function::NewInstance(Local_Function::op_arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        Object::SetAlignedPointerInInternalField(
            Local_Object::op_arrow(&raw const instance),
            0,
            policy as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        ReturnValue_Value::Set_Object(&mut FunctionCallbackInfo_Value::GetReturnValue(info), instance);
    }

    pub unsafe fn SetAccessPolicy(info: *const FunctionCallbackInfo_Value) {
        let isolate = FunctionCallbackInfo_Value::GetIsolate(info);
        if FunctionCallbackInfo_Value::Length(info) < 2
            || !Value::IsObject(Local_Value::op_arrow(&FunctionCallbackInfo_Value::op_index(info, 0)))
        {
            Isolate::ThrowError_47(
                isolate,
                c"Usage: d8.test.setAccessPolicy(object, policy)".as_ptr() as *const [i8; 47],
            );
            return;
        }
        let obj: Local_Object = FunctionCallbackInfo_Value::op_index(info, 0).As_Object();
        if Object::InternalFieldCount(Local_Object::op_arrow(&raw const obj)) == 0 {
            Isolate::ThrowError_38(isolate, c"Object does not support access checks".as_ptr() as *const [i8; 38]);
            return;
        }
        let mut policy: AccessPolicy = 0;
        if !ParseAccessPolicy(isolate, FunctionCallbackInfo_Value::op_index(info, 1), &raw mut policy) {
            return;
        }
        Object::SetAlignedPointerInInternalField(
            Local_Object::op_arrow(&raw const obj),
            0,
            policy as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
    }
}
