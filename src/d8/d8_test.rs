// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-test.cc

use crate::imports::strcmp;
use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView, BackingStore};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, Context_Scope};
use crate::include::v8_data::Data;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunction_00e1, CFunctionBuilderWithFunction_0410,
    CFunctionBuilderWithFunction_06cc, CFunctionBuilderWithFunction_1297, CFunctionBuilderWithFunction_1bf2,
    CFunctionBuilderWithFunction_230c, CFunctionBuilderWithFunction_247d, CFunctionBuilderWithFunction_3e84,
    CFunctionBuilderWithFunction_3f67, CFunctionBuilderWithFunction_48db, CFunctionBuilderWithFunction_5546,
    CFunctionBuilderWithFunction_61ba, CFunctionBuilderWithFunction_7f96, CFunctionBuilderWithFunction_c9a9,
    CFunctionBuilderWithFunction_cbf0, CFunctionBuilderWithFunction_d03b, CFunctionBuilderWithFunction_d2c8,
    CFunctionBuilderWithFunction_d515, CFunctionBuilderWithFunction_d59b, CFunctionBuilderWithFunction_d5dc,
    CFunctionBuilderWithFunction_eb13, FastApiCallbackOptions, FastOneByteString, c_function_info_int64_representation,
    internal_CFunctionBuilderWithFunction_65327, kFastAPIPointerTag, v8_CTypeInfoBuilder_1571b,
    v8_CTypeInfoBuilder_d30bf,
};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{None_, Object, kEmbedderDataTypeTagDefault, side_effect_type};
use crate::include::v8_primitive::{
    BigInt, Integer, Name, Null, Number, Primitive, String_, String__Utf8Value, Undefined, new_string_type,
};
use crate::include::v8_template::{
    FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted, NamedPropertyHandlerConfiguration,
    ObjectTemplate, Signature, Template, constructor_behavior, intercepted, property_handler_flags,
};
use crate::include::v8_typed_array::{TypedArray, Uint8Array};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::__algorithm::clamp::clamp_f64;
use crate::lib::__math::traits::{isfinite, isfinite_f64, isnan_f64};
use crate::lib::span::__Cr_span_af3c9;
use crate::src::api::api::TryToCopyAndConvertArrayToCppBuffer_2048_f64;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_45e13;
use crate::src::base::logging::{
    CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpGTImpl_i32_i32, V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
    base_CmpEQImpl_T_T_424_88ed3, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::base::macros::Use;
use crate::src::base::numerics::safe_conversions::{
    IsValueInRangeForNumericType_i32_f64, IsValueInRangeForNumericType_isize_f64, IsValueInRangeForNumericType_u32_f64,
    IsValueInRangeForNumericType_usize_f64,
};
use crate::src::common::globals::{kMaxSafeInteger, kMinSafeInteger};
use crate::src::copies::base::logging::{CmpEQImpl_i32_isize, CmpEQImpl_isize_isize, CmpLEImpl_f64_f64};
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
    pub unsafe fn ThrowNoFallbackFastCallback(receiver: Local<Object>) -> i32 {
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
        Isolate::ThrowError_i8_array_ref::<29, 29>(
            isolate,
            c"Exception from fast callback".as_ptr() as *const [i8; 29],
        );
        0
    }

    pub unsafe fn ThrowNoFallbackFastCallback_plain(p0: usize) -> i32 {
        Self::ThrowNoFallbackFastCallback(rt::same_bytes(p0))
    }

    #[inline]
    pub unsafe fn ThrowFallbackSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        Isolate::ThrowError_i8_array_ref::<29, 29>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"Exception from slow callback".as_ptr() as *const [i8; 29],
        );
    }

    #[inline]
    pub unsafe fn CopyStringFastCallback(
        receiver: Local<Object>,
        source: *const FastOneByteString,
        out: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsUint8Array(Local::<Object>::op_arrow(&raw const out) as *const Value) {
            Isolate::ThrowError_i8_array_ref::<66, 66>(
                (*options).isolate,
                c"Invalid parameter, the second parameter has to be a a Uint8Array.".as_ptr() as *const [i8; 66],
            );
            return;
        }
        let array = out.v8_As_const_432_fa655::<Uint8Array>();
        if TypedArray::Length(Local::<Uint8Array>::op_arrow(&raw const array) as *mut TypedArray)
            < (*source).length as usize
        {
            Isolate::ThrowError_i8_array_ref::<51, 51>(
                (*options).isolate,
                c"Invalid parameter, destination array is too small.".as_ptr() as *const [i8; 51],
            );
            return;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<Uint8Array>::op_arrow(&raw const array) as *mut ArrayBufferView,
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
    pub unsafe fn CopyStringSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn AddAllFastCallback(
        receiver: Local<Object>,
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
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
        receiver: Local<Object>,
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
    pub unsafe fn AddAllSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 0
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            sum += Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 2
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            sum += Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 3
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 3)))
        {
            sum += Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 3)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 4
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 4)))
        {
            sum += Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 4)),
                Isolate::GetCurrentContext(isolate),
            ));
        } else {
            sum += f64::NAN;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 5
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 5)))
        {
            sum += Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 5)),
                Isolate::GetCurrentContext(isolate),
            ));
        } else {
            sum += f64::NAN;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn AddAllSequenceJSArrayHelper(isolate: *mut Isolate, seq_arg: Local<Array>) -> f64 {
        if (*v8_flags.p()).fuzzing.to_bool() {
            // TODO(418936518): The code below may trigger deopt. Once deopt support
            // for fast API calls with return values is supported, remove this early
            // return here again.
            return 0.0;
        }
        let mut sum: f64 = 0.0;
        let length = Array::Length(Local::<Array>::op_arrow(&raw const seq_arg));
        if length > 1024 {
            Isolate::ThrowError_i8_array_ref::<53, 53>(
                isolate,
                c"Invalid length of array, must be between 0 and 1024.".as_ptr() as *const [i8; 53],
            );
            return sum;
        }
        for i in 0..length {
            let mut maybe_element = Object::Get_Local_Context_Local_Value(
                Local::<Array>::op_arrow(&raw const seq_arg) as *mut Object,
                Isolate::GetCurrentContext(isolate),
                Local::<Value>::new_T_373::<Integer>(Integer::NewFromUnsigned(isolate, i)),
            );
            if maybe_element.IsEmpty() {
                return sum;
            }
            let element = MaybeLocal::<Value>::ToLocalChecked(&raw mut maybe_element);
            if Value::IsNumber(Local::<Value>::op_arrow(&raw const element)) {
                let value = Number::Value(Local::<Number>::op_arrow(&MaybeLocal::<Number>::ToLocalChecked(
                    &mut Value::ToNumber(
                        Local::<Value>::op_arrow(&raw const element),
                        Isolate::GetCurrentContext(isolate),
                    ),
                )));
                sum += value;
            } else if Value::IsUndefined(Local::<Value>::op_arrow(&raw const element)) {
                // Hole: ignore the element.
            } else {
                Isolate::ThrowError_i8_array_ref::<35, 35>(
                    isolate,
                    c"unexpected element type in JSArray".as_ptr() as *const [i8; 35],
                );
                return sum;
            }
        }
        sum
    }

    #[inline]
    pub unsafe fn AddAllSequenceFastCallback(
        receiver: Local<Object>,
        seq_arg: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        if Value::IsUint32Array(Local::<Object>::op_arrow(&raw const seq_arg) as *const Value) {
            return Self::AddAllTypedArrayFastCallback_u32(
                receiver,
                Local::<Value>::new_T_373::<Object>(seq_arg),
                options,
            );
        }
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsArray(Local::<Object>::op_arrow(&raw const seq_arg) as *const Value) {
            Isolate::ThrowError_i8_array_ref::<50, 50>(
                (*options).isolate,
                c"This method expects an array as a first argument.".as_ptr() as *const [i8; 50],
            );
            return 0.0;
        }
        let array = seq_arg.v8_As_const_432_fa655::<Array>();
        let length = Array::Length(Local::<Array>::op_arrow(&raw const array));
        if length > 1024 {
            Isolate::ThrowError_i8_array_ref::<53, 53>(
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
    pub unsafe fn AddAllSequenceSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
            Isolate::ThrowError_i8_array_ref::<42, 42>(
                isolate,
                c"This method expects at least 1 arguments.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        if Value::IsTypedArray(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            Self::AddAllTypedArraySlowCallback(info);
            return;
        }
        if Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            Self::AddAllSlowCallback(info);
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if Value::IsUndefined(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            let dummy_result: f64 = 0.0;
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, dummy_result),
            );
            return;
        }
        if !Value::IsArray(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<50, 50>(
                isolate,
                c"This method expects an array as a first argument.".as_ptr() as *const [i8; 50],
            );
            return;
        }
        let seq_arg = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<Array>();
        let sum = Self::AddAllSequenceJSArrayHelper(isolate, seq_arg);
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn AddAllTypedArrayFastCallback_f64(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<TypedArray>::op_arrow(&typed_array_arg.v8_As_const_432_fa655::<TypedArray>())
                    as *mut ArrayBufferView,
            ))) as *mut f64;
        let length = ArrayBufferView::ByteLength(Local::<TypedArray>::op_arrow(
            &typed_array_arg.v8_As_const_432_fa655::<TypedArray>(),
        ) as *mut ArrayBufferView)
            / size_of::<f64>();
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
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<TypedArray>::op_arrow(&typed_array_arg.v8_As_const_432_fa655::<TypedArray>())
                    as *mut ArrayBufferView,
            ))) as *mut f32;
        let length = ArrayBufferView::ByteLength(Local::<TypedArray>::op_arrow(
            &typed_array_arg.v8_As_const_432_fa655::<TypedArray>(),
        ) as *mut ArrayBufferView)
            / size_of::<f32>();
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
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<TypedArray>::op_arrow(&typed_array_arg.v8_As_const_432_fa655::<TypedArray>())
                    as *mut ArrayBufferView,
            ))) as *mut i32;
        let length = ArrayBufferView::ByteLength(Local::<TypedArray>::op_arrow(
            &typed_array_arg.v8_As_const_432_fa655::<TypedArray>(),
        ) as *mut ArrayBufferView)
            / size_of::<i32>();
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
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<TypedArray>::op_arrow(&typed_array_arg.v8_As_const_432_fa655::<TypedArray>())
                    as *mut ArrayBufferView,
            ))) as *mut isize;
        let length = ArrayBufferView::ByteLength(Local::<TypedArray>::op_arrow(
            &typed_array_arg.v8_As_const_432_fa655::<TypedArray>(),
        ) as *mut ArrayBufferView)
            / size_of::<isize>();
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
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<TypedArray>::op_arrow(&typed_array_arg.v8_As_const_432_fa655::<TypedArray>())
                    as *mut ArrayBufferView,
            ))) as *mut u8;
        let length = ArrayBufferView::ByteLength(Local::<TypedArray>::op_arrow(
            &typed_array_arg.v8_As_const_432_fa655::<TypedArray>(),
        ) as *mut ArrayBufferView);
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
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<TypedArray>::op_arrow(&typed_array_arg.v8_As_const_432_fa655::<TypedArray>())
                    as *mut ArrayBufferView,
            ))) as *mut u32;
        let length = ArrayBufferView::ByteLength(Local::<TypedArray>::op_arrow(
            &typed_array_arg.v8_As_const_432_fa655::<TypedArray>(),
        ) as *mut ArrayBufferView)
            / size_of::<u32>();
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
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0.0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&raw const typed_array_arg)) {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                (*options).isolate,
                c"This method expects a TypedArray as a first argument.".as_ptr() as *const [i8; 54],
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
                Local::<TypedArray>::op_arrow(&typed_array_arg.v8_As_const_432_fa655::<TypedArray>())
                    as *mut ArrayBufferView,
            ))) as *mut usize;
        let length = ArrayBufferView::ByteLength(Local::<TypedArray>::op_arrow(
            &typed_array_arg.v8_As_const_432_fa655::<TypedArray>(),
        ) as *mut ArrayBufferView)
            / size_of::<usize>();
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
    pub unsafe fn AddAllTypedArraySlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            Isolate::ThrowError_i8_array_ref::<42, 42>(
                isolate,
                c"This method expects at least 1 arguments.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        if !Value::IsTypedArray(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<55, 55>(
                isolate,
                c"This method expects a TypedArray as a second argument.".as_ptr() as *const [i8; 55],
            );
            return;
        }
        let typed_array_arg = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<TypedArray>();
        let length = TypedArray::Length(Local::<TypedArray>::op_arrow(&raw const typed_array_arg));
        let data = BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local::<ArrayBufferBase>::op_arrow(
                &ArrayBufferView::GetBuffer(
                    Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *mut ArrayBufferView
                ),
            )))
            .0
            .op_arrow(),
        );
        if Value::IsUint8Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsInt32Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsUint32Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsBigInt64Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsBigUint64Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
        {
            let mut sum: isize = 0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if Value::IsUint8Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value) {
                    sum = sum.wrapping_add(*(data as *mut u8).offset(i as isize) as isize);
                } else if Value::IsInt32Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum = sum.wrapping_add(*(data as *mut i32).offset(i as isize) as isize);
                } else if Value::IsUint32Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum = sum.wrapping_add(*(data as *mut u32).offset(i as isize) as isize);
                } else if Value::IsBigInt64Array(
                    Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value
                ) {
                    sum = sum.wrapping_add(*(data as *mut isize).offset(i as isize));
                } else if Value::IsBigUint64Array(
                    Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value
                ) {
                    sum = sum.wrapping_add(*(data as *mut usize).offset(i as isize) as isize);
                }
                i = i.wrapping_add(1);
            }
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, sum as f64),
            );
        } else if Value::IsFloat32Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
            || Value::IsFloat64Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value)
        {
            let mut sum: f64 = 0.0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if Value::IsFloat32Array(Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value) {
                    sum += *(data as *mut f32).offset(i as isize) as f64;
                } else if Value::IsFloat64Array(
                    Local::<TypedArray>::op_arrow(&raw const typed_array_arg) as *const Value
                ) {
                    sum += *(data as *mut f64).offset(i as isize);
                }
                i = i.wrapping_add(1);
            }
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, sum),
            );
        } else {
            Isolate::ThrowError_i8_array_ref::<34, 34>(
                isolate,
                c"TypedArray type is not supported.".as_ptr() as *const [i8; 34],
            );
            return;
        }
    }

    #[inline]
    pub unsafe fn Add32BitIntFastCallback(
        receiver: Local<Object>,
        arg_i32: i32,
        arg_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        arg_i32.wrapping_add(arg_u32 as i32)
    }

    pub unsafe fn Add32BitIntFastCallback_plain(p0: usize, p1: i32, p2: u32, p3: *mut FastApiCallbackOptions) -> i32 {
        Self::Add32BitIntFastCallback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn Add32BitIntSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 0
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            sum += Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn AddAll32BitIntFastCallback_8Args(
        receiver: Local<Object>,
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
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result = (arg1_i32 as isize)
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
        receiver: Local<Object>,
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
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let result = (arg1_i32 as isize)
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
        receiver: Local<Object>,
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
    pub unsafe fn AddAll32BitIntSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::GetCurrentContext(isolate);
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 0
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            sum += Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            sum += Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 2
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            sum += Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 3
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 3)))
        {
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 3)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 4
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 4)))
        {
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 4)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 5
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 5)))
        {
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 5)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 7
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 6)))
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 7)))
        {
            // info[6] and info[7] only get handled together, because we want to
            // have functions in the list of overloads with 6 parameters and with 8
            // parameters, but not with 7 parameters.
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 6)),
                context,
            )) as f64;
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 7)),
                context,
            )) as f64;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn AddAllAnnotateFastCallback_2(
        receiver: Local<Object>,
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
    pub unsafe fn AddAllAnnotateSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            sum += Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 2
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            sum += Maybe::<u32>::v8_FromJust_d919d(&mut Value::Uint32Value(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 3
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 3)))
        {
            sum += Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 3)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::Length(info) > 4
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 4)))
        {
            sum += Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 4)),
                Isolate::GetCurrentContext(isolate),
            )) as f64;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn EnforceRangeCompare_i32(
        receiver: Local<Object>,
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
        receiver: Local<Object>,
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
        receiver: Local<Object>,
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
        receiver: Local<Object>,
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
    pub unsafe fn EnforceRangeCompareSlowCallback_i32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 0
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_i32_f64(real_arg);
        if in_range {
            let mut checked_arg: i32 = 0;
            if FunctionCallbackInfo::<Value>::Length(info) > 1
                && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                    Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_i32_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_i32(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::Set_bool(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                rt::f64_to_i32(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_i8_array_ref::<23, 23>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Argument out of range.".as_ptr() as *const [i8; 23],
            );
        }
    }

    #[inline]
    pub unsafe fn EnforceRangeCompareSlowCallback_isize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 0
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_isize_f64(real_arg);
        if in_range {
            let mut checked_arg: isize = 0;
            if FunctionCallbackInfo::<Value>::Length(info) > 1
                && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                    Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_isize_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_isize(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::Set_bool(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                rt::f64_to_isize(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_i8_array_ref::<23, 23>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Argument out of range.".as_ptr() as *const [i8; 23],
            );
        }
    }

    #[inline]
    pub unsafe fn EnforceRangeCompareSlowCallback_u32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 0
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_u32_f64(real_arg);
        if in_range {
            let mut checked_arg: u32 = 0;
            if FunctionCallbackInfo::<Value>::Length(info) > 1
                && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                    Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_u32_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_u32(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::Set_bool(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                rt::f64_to_u32(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_i8_array_ref::<23, 23>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Argument out of range.".as_ptr() as *const [i8; 23],
            );
        }
    }

    #[inline]
    pub unsafe fn EnforceRangeCompareSlowCallback_usize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 0
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = IsValueInRangeForNumericType_usize_f64(real_arg);
        if in_range {
            let mut checked_arg: usize = 0;
            if FunctionCallbackInfo::<Value>::Length(info) > 1
                && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                    Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                    >(info, 1)),
                    Isolate::GetCurrentContext(isolate),
                ));
                if IsValueInRangeForNumericType_usize_f64(checked_arg_as_double) {
                    checked_arg = rt::f64_to_usize(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::Set_bool(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                rt::f64_to_usize(real_arg) == checked_arg,
            );
        } else {
            Isolate::ThrowError_i8_array_ref::<23, 23>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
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
                let _cmp = base_CmpEQImpl_T_T_424_52daf(lower_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(upper_bound, checked_arg);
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
                    // Check if rounding towards nearest even number happened.
                    let _cmp = base_CmpEQImpl_T_T_424_52daf(0, checked_arg % 2);
                    rt::check!(_cmp, V8_Fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                let _cmp = base_CmpEQImpl_T_T_424_52daf(rt::f64_to_i32(real_arg), checked_arg);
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
                    // Check if rounding towards nearest even number happened.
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
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(lower_bound, checked_arg);
                rt::check!(_cmp, V8_Fatal, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(upper_bound, checked_arg);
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
                    // Check if rounding towards nearest even number happened.
                    let _cmp = base_CmpEQImpl_i32_T_443_64a3b(0, checked_arg % 2);
                    rt::check!(_cmp, V8_Fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                let _cmp = base_CmpEQImpl_T_T_424_88ed3(rt::f64_to_u32(real_arg), checked_arg);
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
                    // Check if rounding towards nearest even number happened.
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
        receiver: Local<Object>,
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
        receiver: Local<Object>,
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
        receiver: Local<Object>,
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
        receiver: Local<Object>,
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
    pub unsafe fn ClampCompareSlowCallback_i32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::Length(info) > 2
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            checked_arg_dbl = Number::Value(Local::<Number>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)
                .v8_As_const_432_fa655::<Number>(),
            ));
        }
        let in_range = Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
            && Value::BooleanValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                isolate,
            )
            && IsValueInRangeForNumericType_i32_f64(real_arg)
            && IsValueInRangeForNumericType_i32_f64(checked_arg_dbl);
        let mut checked_arg: i32 = i32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_i32(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_i32(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, result),
            );
        } else {
            let clamped: i32 = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: i32 = i32::MIN;
                let mut upper_bound: i32 = i32::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_i32(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_i32(kMaxSafeInteger);
                }
                rt::f64_to_i32(*clamp_f64(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New_i32(isolate, clamped),
            );
        }
    }

    #[inline]
    pub unsafe fn ClampCompareSlowCallback_isize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::Length(info) > 2
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            checked_arg_dbl = Number::Value(Local::<Number>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)
                .v8_As_const_432_fa655::<Number>(),
            ));
        }
        let in_range = Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
            && Value::BooleanValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                isolate,
            )
            && IsValueInRangeForNumericType_isize_f64(real_arg)
            && IsValueInRangeForNumericType_isize_f64(checked_arg_dbl);
        let mut checked_arg: isize = isize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_isize(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_isize(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, result),
            );
        } else {
            let clamped: isize = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: isize = isize::MIN;
                let mut upper_bound: isize = isize::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_isize(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_isize(kMaxSafeInteger);
                }
                rt::f64_to_isize(*clamp_f64(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, clamped as f64),
            );
        }
    }

    #[inline]
    pub unsafe fn ClampCompareSlowCallback_u32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::Length(info) > 2
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            checked_arg_dbl = Number::Value(Local::<Number>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)
                .v8_As_const_432_fa655::<Number>(),
            ));
        }
        let in_range = Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
            && Value::BooleanValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                isolate,
            )
            && IsValueInRangeForNumericType_u32_f64(real_arg)
            && IsValueInRangeForNumericType_u32_f64(checked_arg_dbl);
        let mut checked_arg: u32 = u32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_u32(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_u32(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, result),
            );
        } else {
            let clamped: u32 = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: u32 = u32::MIN;
                let mut upper_bound: u32 = u32::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_u32(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_u32(kMaxSafeInteger);
                }
                rt::f64_to_u32(*clamp_f64(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New_u32(isolate, clamped),
            );
        }
    }

    #[inline]
    pub unsafe fn ClampCompareSlowCallback_usize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::Length(info) > 1
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            real_arg = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                Isolate::GetCurrentContext(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::Length(info) > 2
            && Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 2)))
        {
            checked_arg_dbl = Number::Value(Local::<Number>::op_arrow(
                &FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 2)
                .v8_As_const_432_fa655::<Number>(),
            ));
        }
        let in_range = Value::IsBoolean(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
            && Value::BooleanValue(
                Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                isolate,
            )
            && IsValueInRangeForNumericType_usize_f64(real_arg)
            && IsValueInRangeForNumericType_usize_f64(checked_arg_dbl);
        let mut checked_arg: usize = usize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_usize(checked_arg_dbl);
            }
            let result = Self::ClampCompareCompute_usize(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, result),
            );
        } else {
            let clamped: usize = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: usize = usize::MIN;
                let mut upper_bound: usize = usize::MAX;
                if (lower_bound as f64) < kMinSafeInteger {
                    lower_bound = rt::f64_to_usize(kMinSafeInteger);
                }
                if upper_bound as f64 > kMaxSafeInteger {
                    upper_bound = rt::f64_to_usize(kMaxSafeInteger);
                }
                rt::f64_to_usize(*clamp_f64(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::Set_T::<Number>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Number::New(isolate, clamped as f64),
            );
        }
    }

    #[inline]
    pub unsafe fn CheckRestrictedFloat32FastCallback(
        receiver: Local<Object>,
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
        receiver: Local<Object>,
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
    pub unsafe fn CheckRestrictedFloat32SlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<27, 27>(
                isolate,
                c"Argument must be a number.".as_ptr() as *const [i8; 27],
            );
            return;
        }
        let param = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
            Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
            Isolate::GetCurrentContext(isolate),
        )) as f32;
        if !isfinite(param) {
            Isolate::ThrowError_i8_array_ref::<34, 34>(
                isolate,
                c"Argument must be a finite number.".as_ptr() as *const [i8; 34],
            );
        }
    }

    #[inline]
    pub unsafe fn CheckRestrictedFloat64SlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<27, 27>(
                isolate,
                c"Argument must be a number.".as_ptr() as *const [i8; 27],
            );
            return;
        }
        let param = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
            Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
            Isolate::GetCurrentContext(isolate),
        ));
        if !isfinite_f64(param) {
            Isolate::ThrowError_i8_array_ref::<34, 34>(
                isolate,
                c"Argument must be a finite number.".as_ptr() as *const [i8; 34],
            );
        }
    }

    #[inline]
    pub unsafe fn IsFastCApiObjectFastCallback(
        receiver: Local<Object>,
        arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return false;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        if !Value::IsObject(Local::<Value>::op_arrow(&raw const arg)) {
            return false;
        }
        let object = arg.v8_As_const_432_fa655::<Object>();
        if !Self::IsValidApiObject(object) {
            return false;
        }
        let isolate = (*options).isolate;
        let _handle_scope_2 = rt::scoped(HandleScope::new(isolate));
        FunctionTemplate::IsLeafTemplateForApiObject(
            Local::<FunctionTemplate>::op_arrow(&PerIsolateData::GetTestApiObjectCtor(PerIsolateData::Get(isolate))),
            Local::<Value>::new_T_373::<Object>(object),
        )
    }

    pub unsafe fn IsFastCApiObjectFastCallback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> bool {
        Self::IsFastCApiObjectFastCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn IsFastCApiObjectSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut result = false;
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"is_valid_api_object should be called with an argument".as_ptr() as *const [i8; 54],
            );
            return;
        }
        if Value::IsObject(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)))
        {
            let object = FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)
            .v8_As_const_432_fa655::<Object>();
            if !Self::IsValidApiObject(object) {
                result = false;
            } else {
                result = FunctionTemplate::IsLeafTemplateForApiObject(
                    Local::<FunctionTemplate>::op_arrow(&PerIsolateData::GetTestApiObjectCtor(PerIsolateData::Get(
                        FunctionCallbackInfo::<Value>::GetIsolate::<
                            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                        >(info),
                    ))),
                    Local::<Value>::new_T_373::<Object>(object),
                );
            }
        }
        ReturnValue::<Value>::Set_bool(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            result,
        );
    }

    #[inline]
    pub unsafe fn CallToNumberFastCallback(
        receiver: Local<Object>,
        arg: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        let _handle_scope_2 = rt::scoped(HandleScope::new((*options).isolate));
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeLocal<Number>>(&mut Value::ToNumber(
            Local::<Object>::op_arrow(&raw const arg) as *const Value,
            Isolate::GetCurrentContext((*options).isolate),
        ))];
    }

    pub unsafe fn CallToNumberFastCallback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::CallToNumberFastCallback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn CallToNumberSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::Length(info) < 1 {
            Isolate::ThrowError_i8_array_ref::<54, 54>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"is_valid_api_object should be called with an argument".as_ptr() as *const [i8; 54],
            );
            return;
        }
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new::<MaybeLocal<Number>>(&mut Value::ToNumber(
            Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
            Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
        ))];
    }

    #[inline]
    pub unsafe fn TestWasmMemoryFastCallback(
        receiver: Local<Object>,
        address: u32,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
        let mem_string = MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
            isolate,
            c"wasm_memory".as_ptr(),
            new_string_type::kNormal,
            -1,
        ));
        let mut mem = Local::<Value>::new();
        if !MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
            &Object::Get_Local_Context_Local_Value(
                Local::<Object>::op_arrow(&raw const receiver),
                context,
                Local::<Value>::new_T_373::<String_>(mem_string),
            ),
            &raw mut mem,
        ) {
            Isolate::ThrowError_i8_array_ref::<78, 78>(
                isolate,
                c"wasm_memory was used when the WebAssembly.Memory was not set on the receiver.".as_ptr()
                    as *const [i8; 78],
            );
            return true;
        }
        if !Value::IsWasmMemoryObject(Local::<Value>::op_arrow(&raw const mem)) {
            Isolate::ThrowError_i8_array_ref::<57, 57>(
                isolate,
                c"wasm_memory property is not a WebAssembly.Memory object.".as_ptr() as *const [i8; 57],
            );
            return true;
        }
        let wasm_memory = mem.v8_As_const_432_fa655::<WasmMemoryObject>();
        let buffer = WasmMemoryObject::GetBuffer(Local::<WasmMemoryObject>::op_arrow(&raw const wasm_memory));
        if address as usize >= ArrayBufferBase::ByteLength(Local::<ArrayBufferBase>::op_arrow(&raw const buffer)) {
            Isolate::ThrowError_i8_array_ref::<39, 39>(
                isolate,
                c"Address out of bounds for Wasm memory.".as_ptr() as *const [i8; 39],
            );
            return true;
        }
        *(ArrayBufferBase::Data(Local::<ArrayBufferBase>::op_arrow(&raw const buffer)) as *mut u8)
            .offset(address as isize) = 42;
        true
    }

    pub unsafe fn TestWasmMemoryFastCallback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) -> bool {
        Self::TestWasmMemoryFastCallback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn TestWasmMemorySlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        Isolate::ThrowError_i8_array_ref::<32, 32>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"should be unreachable from wasm".as_ptr() as *const [i8; 32],
        );
    }

    #[inline]
    pub unsafe fn AssertIsExternal(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        let value = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0);
        if !Value::IsExternal(Local::<Value>::op_arrow(&raw const value)) {
            Isolate::ThrowError_i8_array_ref::<25, 25>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get an external.".as_ptr() as *const [i8; 25],
            );
        }
    }

    #[inline]
    pub unsafe fn GetPointerFastCallback(
        receiver: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
    pub unsafe fn GetPointerSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if (*v8_flags.p()).fuzzing.to_bool() {
            ReturnValue::<Value>::Set_T::<Primitive>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                Null(isolate),
            );
            return;
        }
        ReturnValue::<Value>::Set_T::<External>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            External::New(isolate, self_ as *mut rt::c_void, kFastAPIPointerTag),
        );
    }

    #[inline]
    pub unsafe fn GetNullPointerFastCallback(
        receiver: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
    pub unsafe fn GetNullPointerSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        ReturnValue::<Value>::Set_T::<Primitive>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Null(isolate),
        );
    }

    #[inline]
    pub unsafe fn PassPointerFastCallback(
        receiver: Local<Object>,
        pointer: *mut rt::c_void,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
    pub unsafe fn PassPointerSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::Length(info) != 1 {
            Isolate::ThrowError_i8_array_ref::<43, 43>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Invalid number of arguments, expected one.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let maybe_external = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_aaad3();
        if Value::IsNull(Local::<Value>::op_arrow(&raw const maybe_external)) {
            ReturnValue::<Value>::Set_T::<Value>(
                &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
                >(info),
                maybe_external,
            );
            return;
        }
        if !Value::IsExternal(Local::<Value>::op_arrow(&raw const maybe_external)) {
            Isolate::ThrowError_i8_array_ref::<25, 25>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get an external.".as_ptr() as *const [i8; 25],
            );
            return;
        }
        let external = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<External>();
        ReturnValue::<Value>::Set_T::<External>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            external,
        );
    }

    #[inline]
    pub unsafe fn ComparePointersFastCallback(
        receiver: Local<Object>,
        pointer_a: *mut rt::c_void,
        pointer_b: *mut rt::c_void,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
    pub unsafe fn ComparePointersSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::Length(info) != 2 {
            Isolate::ThrowError_i8_array_ref::<43, 43>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1);
        let pointer_a: *mut rt::c_void = if Value::IsNull(Local::<Value>::op_arrow(&raw const value_a)) {
            std::ptr::null_mut::<rt::c_void>()
        } else if Value::IsExternal(Local::<Value>::op_arrow(&raw const value_a)) {
            External::Value(
                Local::<External>::op_arrow(&value_a.v8_As_const_432_fa655::<External>()),
                kFastAPIPointerTag,
            )
        } else {
            Isolate::ThrowError_i8_array_ref::<44, 44>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get an external as first parameter.".as_ptr() as *const [i8; 44],
            );
            return;
        };
        let pointer_b: *mut rt::c_void = if Value::IsNull(Local::<Value>::op_arrow(&raw const value_b)) {
            std::ptr::null_mut::<rt::c_void>()
        } else if Value::IsExternal(Local::<Value>::op_arrow(&raw const value_b)) {
            External::Value(
                Local::<External>::op_arrow(&value_b.v8_As_const_432_fa655::<External>()),
                kFastAPIPointerTag,
            )
        } else {
            Isolate::ThrowError_i8_array_ref::<45, 45>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get an external as second parameter.".as_ptr() as *const [i8; 45],
            );
            return;
        };
        ReturnValue::<Value>::Set_bool(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            pointer_a == pointer_b,
        );
    }

    #[inline]
    pub unsafe fn sumInt64FastCallback(
        receiver: Local<Object>,
        a: isize,
        b: isize,
        options: *mut FastApiCallbackOptions,
    ) -> isize {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
    pub unsafe fn sumInt64AsNumberSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::Length(info) != 2 {
            Isolate::ThrowError_i8_array_ref::<43, 43>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1);
        if !Value::IsNumber(Local::<Value>::op_arrow(&raw const value_a)) {
            Isolate::ThrowError_i8_array_ref::<41, 41>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a number as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        }
        let mut a: isize = 0;
        if !Self::Convert_isize(
            Number::Value(Local::<Number>::op_arrow(&value_a.v8_As_const_432_fa655::<Number>())),
            &raw mut a,
        ) {
            Isolate::ThrowError_i8_array_ref::<38, 38>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"First number is out of int64_t range.".as_ptr() as *const [i8; 38],
            );
            return;
        }
        if !Value::IsNumber(Local::<Value>::op_arrow(&raw const value_b)) {
            Isolate::ThrowError_i8_array_ref::<42, 42>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a number as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        let mut b: isize = 0;
        if !Self::Convert_isize(
            Number::Value(Local::<Number>::op_arrow(&value_b.v8_As_const_432_fa655::<Number>())),
            &raw mut b,
        ) {
            Isolate::ThrowError_i8_array_ref::<39, 39>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Second number is out of int64_t range.".as_ptr() as *const [i8; 39],
            );
            return;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New(isolate, a.wrapping_add(b) as f64),
        );
    }

    #[inline]
    pub unsafe fn sumInt64AsBigIntSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::Length(info) != 2 {
            Isolate::ThrowError_i8_array_ref::<43, 43>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1);
        let a: isize = if Value::IsBigInt(Local::<Value>::op_arrow(&raw const value_a)) {
            BigInt::Int64Value(
                Local::<BigInt>::op_arrow(&value_a.v8_As_const_432_fa655::<BigInt>()),
                std::ptr::null_mut::<bool>(),
            )
        } else {
            Isolate::ThrowError_i8_array_ref::<41, 41>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a BigInt as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        };
        let b: isize = if Value::IsBigInt(Local::<Value>::op_arrow(&raw const value_b)) {
            BigInt::Int64Value(
                Local::<BigInt>::op_arrow(&value_b.v8_As_const_432_fa655::<BigInt>()),
                std::ptr::null_mut::<bool>(),
            )
        } else {
            Isolate::ThrowError_i8_array_ref::<42, 42>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a BigInt as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        };
        ReturnValue::<Value>::Set_T::<BigInt>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            BigInt::New(isolate, a.wrapping_add(b)),
        );
    }

    #[inline]
    pub unsafe fn sumUint64FastCallback(
        receiver: Local<Object>,
        a: usize,
        b: usize,
        options: *mut FastApiCallbackOptions,
    ) -> usize {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                (*options).isolate,
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return 0;
        }
        (*self_).fast_call_count_ = (*self_).fast_call_count_.wrapping_add(1);
        // This CHECK here is unnecessary, but it keeps this function from getting
        // merged with `sumInt64FastCallback`. There is a test which relies on
        // `sumUint64FastCallback` and `sumInt64FastCallback` being different call
        // targets.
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
    pub unsafe fn sumUint64AsNumberSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::Length(info) != 2 {
            Isolate::ThrowError_i8_array_ref::<43, 43>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1);
        if !Value::IsNumber(Local::<Value>::op_arrow(&raw const value_a)) {
            Isolate::ThrowError_i8_array_ref::<41, 41>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a number as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        }
        let mut a: usize = 0;
        if !Self::Convert_usize(
            Number::Value(Local::<Number>::op_arrow(&value_a.v8_As_const_432_fa655::<Number>())),
            &raw mut a,
        ) {
            Isolate::ThrowError_i8_array_ref::<39, 39>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"First number is out of uint64_t range.".as_ptr() as *const [i8; 39],
            );
            return;
        }
        if !Value::IsNumber(Local::<Value>::op_arrow(&raw const value_b)) {
            Isolate::ThrowError_i8_array_ref::<42, 42>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a number as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        }
        let mut b: usize = 0;
        if !Self::Convert_usize(
            Number::Value(Local::<Number>::op_arrow(&value_b.v8_As_const_432_fa655::<Number>())),
            &raw mut b,
        ) {
            Isolate::ThrowError_i8_array_ref::<40, 40>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Second number is out of uint64_t range.".as_ptr() as *const [i8; 40],
            );
            return;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New(isolate, a.wrapping_add(b) as f64),
        );
    }

    #[inline]
    pub unsafe fn sumUint64AsBigIntSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::Length(info) != 2 {
            Isolate::ThrowError_i8_array_ref::<43, 43>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Invalid number of arguments, expected two.".as_ptr() as *const [i8; 43],
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 1);
        let a: usize = if Value::IsBigInt(Local::<Value>::op_arrow(&raw const value_a)) {
            BigInt::Uint64Value(
                Local::<BigInt>::op_arrow(&value_a.v8_As_const_432_fa655::<BigInt>()),
                std::ptr::null_mut::<bool>(),
            )
        } else {
            Isolate::ThrowError_i8_array_ref::<41, 41>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a BigInt as first parameter.".as_ptr() as *const [i8; 41],
            );
            return;
        };
        let b: usize = if Value::IsBigInt(Local::<Value>::op_arrow(&raw const value_b)) {
            BigInt::Uint64Value(
                Local::<BigInt>::op_arrow(&value_b.v8_As_const_432_fa655::<BigInt>()),
                std::ptr::null_mut::<bool>(),
            )
        } else {
            Isolate::ThrowError_i8_array_ref::<42, 42>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"Did not get a BigInt as second parameter.".as_ptr() as *const [i8; 42],
            );
            return;
        };
        ReturnValue::<Value>::Set_T::<BigInt>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            BigInt::NewFromUnsigned(isolate, a.wrapping_add(b)),
        );
    }

    #[inline]
    pub unsafe fn AttributeGetterSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        ReturnValue::<Value>::Set_i32(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            (*self_).attribute_value_,
        );
    }

    #[inline]
    pub unsafe fn AttributeGetterFastCallback(receiver: Local<Object>, options: *mut FastApiCallbackOptions) -> i32 {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
    pub unsafe fn AttributeSetterSlowCallback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        (*self_).slow_call_count_ = (*self_).slow_call_count_.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::Length(info) < 1
            || !Value::IsNumber(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<47, 47>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"The attribute requires a number as a new value".as_ptr() as *const [i8; 47],
            );
            return;
        }
        let double_val = Maybe::<f64>::v8_FromJust_d919d(&mut Value::NumberValue(
            Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)),
            Isolate::GetCurrentContext(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
        ));
        if !IsValueInRangeForNumericType_i32_f64(double_val) {
            Isolate::ThrowError_i8_array_ref::<49, 49>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"New value of attribute is not within int32 range".as_ptr() as *const [i8; 49],
            );
            return;
        }
        (*self_).attribute_value_ = rt::f64_to_i32(double_val);
    }

    #[inline]
    pub unsafe fn AttributeSetterFastCallback(
        receiver: Local<Object>,
        value: i32,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::UnwrapObject(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::ThrowError_i8_array_ref::<64, 64>(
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
    pub unsafe fn FastCallCount(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New_i32(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                (*self_).fast_call_count(),
            ),
        );
    }

    #[inline]
    pub unsafe fn SlowCallCount(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        ReturnValue::<Value>::Set_T::<Number>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Number::New_i32(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                (*self_).slow_call_count(),
            ),
        );
    }

    #[inline]
    pub unsafe fn ResetCounts(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        Self::reset_counts(self_);
        ReturnValue::<Value>::Set_T::<Primitive>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            Undefined(FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info)),
        );
    }

    #[inline]
    pub unsafe fn SupportsFPParams(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::UnwrapObject(FunctionCallbackInfo::<Value>::This::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
        >(info));
        if self_.is_null() {
            Isolate::ThrowError_i8_array_ref::<64, 64>(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                c"This method is not defined on objects inheriting from FastCAPI.".as_ptr() as *const [i8; 64],
            );
            return;
        }
        ReturnValue::<Value>::Set_bool(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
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
    pub unsafe fn IsValidApiObject(object: Local<Object>) -> bool {
        if Value::IsInt32(Local::<Object>::op_arrow(&raw const object) as *const Value) {
            return false;
        }
        let instance_type = Internals::GetInstanceType(ValueHelper::ValueAsAddress::<Object>(
            Local::<Object>::op_deref(&raw const object),
        ));
        base_IsInRange_T_T_T_20_45e13(
            instance_type,
            crate::instance_types::api::kFirstJSApiObjectType,
            crate::instance_types::api::kLastJSApiObjectType,
        ) || instance_type == crate::instance_types::api::kJSSpecialApiObjectType
    }

    #[inline]
    pub unsafe fn UnwrapObject(object: Local<Object>) -> *mut Self {
        if !Self::IsValidApiObject(object) {
            return std::ptr::null_mut::<Self>();
        }
        if Object::InternalFieldCount(Local::<Object>::op_arrow(&raw const object)) <= Self::kV8WrapperObjectIndex {
            return std::ptr::null_mut::<Self>();
        }
        let wrapped = Object::GetAlignedPointerFromInternalField(
            Local::<Object>::op_arrow(&raw const object),
            Self::kV8WrapperObjectIndex,
            kFastCApiTag,
        ) as *mut Self;
        rt::check!(!wrapped.is_null(), V8_Fatal, c"(wrapped) != nullptr");
        wrapped
    }
}

/// The object is statically initialized for simplicity, typically the embedder
/// will take care of managing their C++ objects lifetime.
rt::thread_local! { pub static kFastCApiObject: FastCApiObject = FastCApiObject { fast_call_count_: 0, slow_call_count_: 0, attribute_value_: 0, supports_fp_params_: true }; }

impl FastCApiObject {
    pub unsafe fn instance() -> *mut Self { kFastCApiObject.p() }
}

pub unsafe fn CreateFastCAPIObject(info: *const FunctionCallbackInfo<Value>) {
    if !FunctionCallbackInfo::<Value>::IsConstructCall(info) {
        Isolate::ThrowError_i8_array_ref::<46, 46>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"FastCAPI helper must be constructed with new.".as_ptr() as *const [i8; 46],
        );
        return;
    }
    let api_object = FunctionCallbackInfo::<Value>::This::<
        { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReceiverIndex },
    >(info);
    Object::SetAlignedPointerInInternalField(
        Local::<Object>::op_arrow(&raw const api_object),
        FastCApiObject::kV8WrapperObjectIndex,
        kFastCApiObject.p() as *mut rt::c_void,
        kFastCApiTag,
    );
    Object::SetAccessorProperty(
        Local::<Object>::op_arrow(&raw const api_object),
        Local::<Name>::new_T_373::<String_>(String_::NewFromUtf8Literal_i8_array_ref::<19, 19>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"supports_fp_params".as_ptr() as *const [i8; 19],
            new_string_type::kNormal,
        )),
        MaybeLocal::<Function>::ToLocalChecked(&mut FunctionTemplate::GetFunction(
            Local::<FunctionTemplate>::op_arrow(&FunctionTemplate::New(
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
                Some(FastCApiObject::SupportsFPParams),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                constructor_behavior::kAllow,
                side_effect_type::kHasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            MaybeLocal::<Context>::ToLocalChecked(&mut Object::GetCreationContext_Isolate_ptr(
                Local::<Object>::op_arrow(&raw const api_object),
                FunctionCallbackInfo::<Value>::GetIsolate::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info),
            )),
        )),
        Local::<Function>::new(),
        None_,
    );
}

impl Shell {
    pub unsafe fn CreateTestFastCApiTemplate(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        let api_obj_ctor = FunctionTemplate::New(
            isolate,
            Some(CreateFastCAPIObject),
            Local::<Data>::new(),
            Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"throw_no_fallback".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ThrowFallbackSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"copy_string".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CopyStringSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            Local::<Name>::new_T_373::<String_>(MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
                isolate,
                c"fast_attribute".as_ptr(),
                new_string_type::kNormal,
                -1,
            ))),
            FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AttributeGetterSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_sequence".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllSequenceSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_uint8_typed_array".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_int32_typed_array".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_int64_typed_array".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_uint64_typed_array".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_uint32_typed_array".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_float32_typed_array".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_no_options".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_float64_typed_array".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllTypedArraySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_overload".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::NewWithCFunctionOverloads(
                isolate,
                Some(FastCApiObject::AddAllSequenceSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                &__Cr_span_af3c9::<CFunction, *const CFunction>::__Cr_new_T_usize_439_c8865(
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"overloaded_add_all_32bit_int".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::NewWithCFunctionOverloads(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                signature,
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                &__Cr_span_af3c9::<CFunction, *const CFunction>::__Cr_new_T_usize_439_c8865(
                    Shell_CreateTestFastCApiTemplate_c_function_overloads.p() as *const CFunction,
                    2,
                ),
            )),
            None_,
        );
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"overloaded_add_all_8args".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"overloaded_add_all_32bit_int_no_sig".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::NewWithCFunctionOverloads(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                constructor_behavior::kThrow,
                side_effect_type::kHasSideEffect,
                &__Cr_span_af3c9::<CFunction, *const CFunction>::__Cr_new_T_usize_439_c8865(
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_32bit_int".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::Add32BitIntSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_annotate_enforce_range".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAllAnnotateSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // Testing enforce range annotation.

        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func.p() =
                CFunctionBuilderWithFunction_247d::internal_Build_0_693_aa601(
                    &mut CFunctionBuilderWithFunction_cbf0::Arg(
                        &mut CFunctionBuilder::internal_Fn__fn_737_7d34d::<i32>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::EnforceRangeCompare_i32_plain),
                        ),
                    ),
                );
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_i32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"enforce_range_compare_i32".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_i32),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func.p() =
                CFunctionBuilderWithFunction_d515::internal_Build_0_693_5bf8c(
                    &mut CFunctionBuilderWithFunction_d5dc::Arg(
                        &mut CFunctionBuilder::internal_Fn__fn_737_7d34d::<u32>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::EnforceRangeCompare_u32_plain),
                        ),
                    ),
                );
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_u32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"enforce_range_compare_u32".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_u32),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func.p() =
                CFunctionBuilderWithFunction_5546::internal_Build_0_693_74d4c(
                    &mut CFunctionBuilderWithFunction_eb13::Arg(&mut CFunctionBuilder::internal_Fn__fn_737_7d34d::<
                        isize,
                    >(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::EnforceRangeCompare_isize_plain),
                    )),
                );
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_i64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"enforce_range_compare_i64".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_isize),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func.p() =
                CFunctionBuilderWithFunction_d03b::internal_Build_0_693_28c91(
                    &mut CFunctionBuilderWithFunction_1bf2::Arg(&mut CFunctionBuilder::internal_Fn__fn_737_7d34d::<
                        usize,
                    >(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::EnforceRangeCompare_usize_plain),
                    )),
                );
            Shell_CreateTestFastCApiTemplate_enforce_range_compare_u64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"enforce_range_compare_u64".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::EnforceRangeCompareSlowCallback_usize),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // Testing clamp annotation.

        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func.p() =
                CFunctionBuilderWithFunction_230c::internal_Build_0_693_3718e(
                    &mut internal_CFunctionBuilderWithFunction_65327::<v8_CTypeInfoBuilder_1571b<i32>>::Arg(
                        &mut CFunctionBuilder::internal_Fn__fn_737_3b4e1::<i32>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::ClampCompare_i32_plain),
                        ),
                    ),
                );
            Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"clamp_compare_i32".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_i32),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func.p() =
                CFunctionBuilderWithFunction_1297::internal_Build_0_693_d8c8c(
                    &mut internal_CFunctionBuilderWithFunction_65327::<v8_CTypeInfoBuilder_1571b<u32>>::Arg(
                        &mut CFunctionBuilder::internal_Fn__fn_737_3b4e1::<u32>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::ClampCompare_u32_plain),
                        ),
                    ),
                );
            Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"clamp_compare_u32".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_u32),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func.p() =
                CFunctionBuilderWithFunction_c9a9::internal_Build_0_693_097a0(
                    &mut internal_CFunctionBuilderWithFunction_65327::<v8_CTypeInfoBuilder_1571b<isize>>::Arg(
                        &mut CFunctionBuilder::internal_Fn__fn_737_3b4e1::<isize>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::ClampCompare_isize_plain),
                        ),
                    ),
                );
            Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"clamp_compare_i64".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_isize),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func.p() =
                CFunctionBuilderWithFunction_0410::internal_Build_0_693_5fff2(
                    &mut internal_CFunctionBuilderWithFunction_65327::<v8_CTypeInfoBuilder_1571b<usize>>::Arg(
                        &mut CFunctionBuilder::internal_Fn__fn_737_3b4e1::<usize>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::ClampCompare_usize_plain),
                        ),
                    ),
                );
            Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"clamp_compare_u64".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ClampCompareSlowCallback_usize),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // Testing restricted float annotation.

        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func.p() =
                CFunctionBuilderWithFunction_06cc::internal_Build_0_693_2a56d(
                    &mut CFunctionBuilderWithFunction_3f67::Arg(&mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                        unsafe fn(usize, f32, *mut FastApiCallbackOptions),
                        (),
                        f32,
                        false,
                    >(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::CheckRestrictedFloat32FastCallback_plain),
                    )),
                );
            Shell_CreateTestFastCApiTemplate_check_restricted_float32_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"check_restricted_float32".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CheckRestrictedFloat32SlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func.p() =
                CFunctionBuilderWithFunction_48db::internal_Build_0_693_ac452(
                    &mut CFunctionBuilderWithFunction_d2c8::Arg(&mut CFunctionBuilder::internal_Fn__fn_737_ab455::<
                        unsafe fn(usize, f64, *mut FastApiCallbackOptions),
                        (),
                        f64,
                        false,
                    >(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::CheckRestrictedFloat64FastCallback_plain),
                    )),
                );
            Shell_CreateTestFastCApiTemplate_check_restricted_float64_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"check_restricted_float64".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CheckRestrictedFloat64SlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"is_fast_c_api_object".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::IsFastCApiObjectSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"call_to_number".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::CallToNumberSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"test_wasm_memory".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::TestWasmMemorySlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
                Local::<Signature>::new(),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"assert_is_external".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AssertIsExternal),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"get_pointer".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::GetPointerSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"get_null_pointer".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::GetNullPointerSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"pass_pointer".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::PassPointerSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"compare_pointers".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ComparePointersSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
                CFunctionBuilderWithFunction_d59b::internal_Build_0_693_5e440(
                    &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                        unsafe fn(usize, isize, isize, *mut FastApiCallbackOptions) -> isize,
                        isize,
                        isize,
                        isize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sumInt64FastCallback_plain)
                    ),
                );
            Shell_CreateTestFastCApiTemplate_sum_int64_as_number_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"sum_int64_as_number".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumInt64AsNumberSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
                CFunctionBuilderWithFunction_d59b::internal_Build_1_693_25099(
                    &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                        unsafe fn(usize, isize, isize, *mut FastApiCallbackOptions) -> isize,
                        isize,
                        isize,
                        isize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sumInt64FastCallback_plain)
                    ),
                );
            Shell_CreateTestFastCApiTemplate_sum_int64_as_bigint_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"sum_int64_as_bigint".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumInt64AsBigIntSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
                CFunctionBuilderWithFunction_7f96::internal_Build_0_693_48d23(
                    &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                        unsafe fn(usize, usize, usize, *mut FastApiCallbackOptions) -> usize,
                        usize,
                        usize,
                        usize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sumUint64FastCallback_plain)
                    ),
                );
            Shell_CreateTestFastCApiTemplate_sum_uint64_as_number_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"sum_uint64_as_number".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumUint64AsNumberSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
                CFunctionBuilderWithFunction_7f96::internal_Build_1_693_d4f76(
                    &mut CFunctionBuilder::internal_Fn__fn_737_4980f::<
                        unsafe fn(usize, usize, usize, *mut FastApiCallbackOptions) -> usize,
                        usize,
                        usize,
                        usize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sumUint64FastCallback_plain)
                    ),
                );
            Shell_CreateTestFastCApiTemplate_sum_uint64_as_bigint_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"sum_uint64_as_bigint".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::sumUint64AsBigIntSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"fast_call_count".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::FastCallCount),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"slow_call_count".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::SlowCallCount),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"reset_counts".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::ResetCounts),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func_guard.begin() {
            *Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func.p() =
                CFunctionBuilderWithFunction_00e1::internal_Build_0_693_0d596(
                    &mut CFunctionBuilderWithFunction_61ba::Arg::<v8_CTypeInfoBuilder_d30bf<u32, 2>>(
                        &mut CFunctionBuilderWithFunction_3e84::Arg::<v8_CTypeInfoBuilder_1571b<u32>>(
                            &mut CFunctionBuilder::Fn__i32_Local_Object_efc9(
                                &mut CFunctionBuilder::new(),
                                Some(FastCApiObject::AddAll32BitIntFastCallback_5Args_plain),
                            ),
                        ),
                    ),
                );
            Shell_CreateTestFastCApiTemplate_add_all_32bit_int_5args_enforce_range_c_func_guard.end();
        }
        Template::Set_Isolate_ptr(
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::PrototypeTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )) as *mut Template,
            isolate,
            c"add_all_5args_enforce_range".as_ptr(),
            Local::<Data>::new_T_373::<FunctionTemplate>(FunctionTemplate::New(
                isolate,
                Some(FastCApiObject::AddAll32BitIntSlowCallback),
                Local::<Data>::new_T_373::<Value>(Local::<Value>::new()),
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
            Local::<ObjectTemplate>::op_arrow(&FunctionTemplate::InstanceTemplate(
                Local::<FunctionTemplate>::op_arrow(&raw const api_obj_ctor),
            )),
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

// Testing enforce range annotation.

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

// Testing clamp annotation.

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i32_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u32_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_i64_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func: rt::Global<CFunction> = rt::Global::zeroed();

pub static Shell_CreateTestFastCApiTemplate_clamp_compare_u64_c_func_guard: rt::StaticGuard = rt::StaticGuard::new();

// Testing restricted float annotation.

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

pub unsafe fn CreateLeafInterfaceObject(info: *const FunctionCallbackInfo<Value>) {
    if !FunctionCallbackInfo::<Value>::IsConstructCall(info) {
        Isolate::ThrowError_i8_array_ref::<55, 55>(
            FunctionCallbackInfo::<Value>::GetIsolate::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info),
            c"LeafInterfaceType helper must be constructed with new.".as_ptr() as *const [i8; 55],
        );
    }
}

impl Shell {
    pub unsafe fn CreateLeafInterfaceTypeTemplate(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        let leaf_object_ctor = FunctionTemplate::New(
            isolate,
            Some(CreateLeafInterfaceObject),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::SetClassName(
            Local::<FunctionTemplate>::op_arrow(&raw const leaf_object_ctor),
            String_::NewFromUtf8Literal_i8_array_ref::<18, 18>(
                isolate,
                c"LeafInterfaceType".as_ptr() as *const [i8; 18],
                new_string_type::kNormal,
            ),
        );
        leaf_object_ctor
    }
}

pub unsafe fn D8InterceptCallback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> Intercepted {
    D8InterceptCallback(rt::same_bytes(p0), p1)
}

pub unsafe fn D8InterceptCallback(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::GetIsolate::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info);
    let data = PropertyCallbackInfo::<Value>::DataV2::<
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kCallbackInfoIndex },
        { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kIsolateIndex },
    >(info)
    .v8_As_const_432_fa655::<Value>();
    if !Value::IsFunction(Local::<Value>::op_arrow(&raw const data)) {
        Isolate::ThrowError_i8_array_ref::<40, 40>(
            isolate,
            c"Interceptor callback must be a function".as_ptr() as *const [i8; 40],
        );
        return intercepted::kYes;
    }
    let context = Isolate::GetCurrentContext(isolate);
    let fn_ = data.v8_As_const_432_fa655::<Function>();
    let mut argv: [Local<Value>; 1] = [Local::<Value>::new_T_373::<Name>(property)];
    let mut ret_ = Local::<Value>::new();
    if MaybeLocal::<Value>::v8_ToLocal_T_const_756_2b9e9(
        &Function::Call(
            Local::<Function>::op_arrow(&raw const fn_),
            context,
            Local::<Value>::new_T_373::<Object>(PropertyCallbackInfo::<Value>::Holder::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kHolderIndex },
            >(info)),
            1,
            &raw mut argv as *mut Local<Value>,
        ),
        &raw mut ret_,
    ) {
        ReturnValue::<Value>::Set_T::<Value>(
            &mut PropertyCallbackInfo::<Value>::GetReturnValue::<
                { PropertyCallbackInfo::<Value>::PropertyCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            ret_,
        );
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

pub unsafe fn ParseAccessPolicy(isolate: *mut Isolate, val: Local<Value>, policy: *mut AccessPolicy) -> bool {
    if Value::IsBoolean(Local::<Value>::op_arrow(&raw const val)) {
        *policy = if Value::BooleanValue(Local::<Value>::op_arrow(&raw const val), isolate) {
            access_policy::kAllow
        } else {
            access_policy::kDeny
        };
        return true;
    }
    if Value::IsString(Local::<Value>::op_arrow(&raw const val)) {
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
    Isolate::ThrowError_i8_array_ref::<81, 81>(
        isolate,
        c"Invalid access policy: expected true, false, \"same-context\", or \"security-token\"".as_ptr()
            as *const [i8; 81],
    );
    false
}

pub unsafe fn D8AccessCheck(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    if Object::InternalFieldCount(Local::<Object>::op_arrow(&raw const accessed_object)) == 0 {
        return true;
    }
    let policy = Object::GetAlignedPointerFromInternalField(
        Local::<Object>::op_arrow(&raw const accessed_object),
        0,
        kEmbedderDataTypeTagDefault,
    ) as AccessPolicy;
    match policy {
        access_policy::kAllow => return true,
        access_policy::kDeny => return false,
        access_policy::kSameContext => {
            let isolate = Isolate::GetCurrent();
            let mut creation_context = Local::<Context>::new();
            if MaybeLocal::<Context>::v8_ToLocal_T_const_756_2b9e9(
                &Object::GetCreationContext_Isolate_ptr(Local::<Object>::op_arrow(&raw const accessed_object), isolate),
                &raw mut creation_context,
            ) {
                return Local::<Context>::op_eq::<Context>(&raw const accessing_context, &raw const creation_context);
            }
            return false;
        }
        access_policy::kSecurityToken => {
            let isolate = Isolate::GetCurrent();
            let mut creation_context = Local::<Context>::new();
            if MaybeLocal::<Context>::v8_ToLocal_T_const_756_2b9e9(
                &Object::GetCreationContext_Isolate_ptr(Local::<Object>::op_arrow(&raw const accessed_object), isolate),
                &raw mut creation_context,
            ) {
                return Value::StrictEquals(
                    Local::<Value>::op_arrow(&Context::GetSecurityToken(Local::<Context>::op_arrow(
                        &raw const accessing_context,
                    ))),
                    Context::GetSecurityToken(Local::<Context>::op_arrow(&raw const creation_context)),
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
    pub unsafe fn CreateInterceptorObject(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) == 0
            || !Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<49, 49>(
                isolate,
                c"Usage: d8.test.createInterceptorObject(function)".as_ptr() as *const [i8; 49],
            );
            return;
        }
        let context = Isolate::GetCurrentContext(isolate);
        let ctor = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const ctor));
        ObjectTemplate::SetHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            &NamedPropertyHandlerConfiguration::new(
                Some(D8InterceptCallback_plain),
                None,
                None,
                None,
                None,
                Local::<Data>::new_T_373::<Value>(FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 0)),
                property_handler_flags::kNone,
            ),
        );
        let mut fn_ = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !MaybeLocal::<Object>::v8_ToLocal_T_const_756_2b9e9(
            &Function::NewInstance(Local::<Function>::op_arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            instance,
        );
    }

    pub unsafe fn CreateAccessCheckedObject(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) == 0 {
            Isolate::ThrowError_i8_array_ref::<49, 49>(
                isolate,
                c"Usage: d8.test.createAccessCheckedObject(policy)".as_ptr() as *const [i8; 49],
            );
            return;
        }
        let mut policy: AccessPolicy = 0;
        if !ParseAccessPolicy(
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
            &raw mut policy,
        ) {
            return;
        }
        let context = Isolate::GetCurrentContext(isolate);
        let ctor = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const ctor));
        ObjectTemplate::SetInternalFieldCount(Local::<ObjectTemplate>::op_arrow(&raw const templ), 1);
        ObjectTemplate::SetAccessCheckCallback(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            Some(D8AccessCheck_plain),
            Local::<Value>::new(),
        );
        let mut fn_ = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !MaybeLocal::<Object>::v8_ToLocal_T_const_756_2b9e9(
            &Function::NewInstance(Local::<Function>::op_arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        Object::SetAlignedPointerInInternalField(
            Local::<Object>::op_arrow(&raw const instance),
            0,
            policy as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            instance,
        );
    }

    pub unsafe fn CreateAccessCheckedInterceptorObject(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) < 2
            || !Value::IsFunction(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1)))
        {
            Isolate::ThrowError_i8_array_ref::<70, 70>(
                isolate,
                c"Usage: d8.test.createAccessCheckedInterceptorObject(policy, function)".as_ptr() as *const [i8; 70],
            );
            return;
        }
        let mut policy: AccessPolicy = 0;
        if !ParseAccessPolicy(
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0),
            &raw mut policy,
        ) {
            return;
        }
        let context = Isolate::GetCurrentContext(isolate);
        let ctor = FunctionTemplate::New(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            constructor_behavior::kAllow,
            side_effect_type::kHasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::InstanceTemplate(Local::<FunctionTemplate>::op_arrow(&raw const ctor));
        ObjectTemplate::SetInternalFieldCount(Local::<ObjectTemplate>::op_arrow(&raw const templ), 1);
        ObjectTemplate::SetAccessCheckCallbackAndHandler(
            Local::<ObjectTemplate>::op_arrow(&raw const templ),
            Some(D8AccessCheck_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(D8InterceptCallback_plain),
                None,
                None,
                None,
                None,
                Local::<Data>::new_T_373::<Value>(FunctionCallbackInfo::<Value>::op_index::<
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                    { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
                >(info, 1)),
                property_handler_flags::kNone,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::kNone,
            ),
            Local::<Value>::new(),
        );
        let mut fn_ = Local::<Function>::new();
        if !MaybeLocal::<Function>::v8_ToLocal_T_const_756_2b9e9(
            &FunctionTemplate::GetFunction(Local::<FunctionTemplate>::op_arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !MaybeLocal::<Object>::v8_ToLocal_T_const_756_2b9e9(
            &Function::NewInstance(Local::<Function>::op_arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        Object::SetAlignedPointerInInternalField(
            Local::<Object>::op_arrow(&raw const instance),
            0,
            policy as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
        ReturnValue::<Value>::Set_T::<Object>(
            &mut FunctionCallbackInfo::<Value>::GetReturnValue::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kReturnValueIndex },
            >(info),
            instance,
        );
    }

    pub unsafe fn SetAccessPolicy(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::GetIsolate::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info);
        if FunctionCallbackInfo::<Value>::Length(info) < 2
            || !Value::IsObject(Local::<Value>::op_arrow(&FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 0)))
        {
            Isolate::ThrowError_i8_array_ref::<47, 47>(
                isolate,
                c"Usage: d8.test.setAccessPolicy(object, policy)".as_ptr() as *const [i8; 47],
            );
            return;
        }
        let obj = FunctionCallbackInfo::<Value>::op_index::<
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
            { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
        >(info, 0)
        .v8_As_const_432_fa655::<Object>();
        if Object::InternalFieldCount(Local::<Object>::op_arrow(&raw const obj)) == 0 {
            Isolate::ThrowError_i8_array_ref::<38, 38>(
                isolate,
                c"Object does not support access checks".as_ptr() as *const [i8; 38],
            );
            return;
        }
        let mut policy: AccessPolicy = 0;
        if !ParseAccessPolicy(
            isolate,
            FunctionCallbackInfo::<Value>::op_index::<
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kFirstJSArgumentIndex },
                { FunctionCallbackInfo::<Value>::FunctionCallbackInfo_Value_Enum_kIsolateIndex },
            >(info, 1),
            &raw mut policy,
        ) {
            return;
        }
        Object::SetAlignedPointerInInternalField(
            Local::<Object>::op_arrow(&raw const obj),
            0,
            policy as *mut rt::c_void,
            kEmbedderDataTypeTagDefault,
        );
    }
}
