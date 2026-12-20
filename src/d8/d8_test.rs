// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-test.cc

use crate::imports::strcmp;
use crate::include::v8_array_buffer::{ArrayBufferBase, ArrayBufferView, BackingStore};
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunctionF64CTypeInfoBuilder,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void_2,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void_2,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectVoid,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Bool,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsValueBool,
    CFunctionBuilderWithFunctionFastApiCallbackOptionsVoid,
    CFunctionBuilderWithFunctionI32CTypeInfoBuilderFastApiCallbackOptions,
    CFunctionBuilderWithFunctionI32CTypeInfoBuilderNone, CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject,
    CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectFastApiCallbackOptions,
    CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectNone, CFunctionBuilderWithFunctionI32FastApiCallbackOptions,
    CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolFastApiCallbackOptions,
    CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolNone, CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize,
    CFunctionBuilderWithFunctionObjectCTypeInfoBuilder,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsBool,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsI32,
    CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone,
    CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolFastApiCallbackOptions,
    CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolNone, CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize,
    CFunctionBuilderWithFunctionVoidCTypeInfoBuilder, CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions,
    CTypeInfoBuilder, CTypeInfoBuilderNone, CTypeInfoFlags, FAST_API_POINTER_TAG, FastApiCallbackOptions,
    FastOneByteString, Int64Representation,
};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo, ReturnValue};
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::{EMBEDDER_DATA_TYPE_TAG_DEFAULT, NONE, Object, SideEffectType};
use crate::include::v8_primitive::{
    BigInt, Integer, Name, NewStringType, Number, Primitive, String, Utf8Value, null, undefined,
};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, ObjectTemplate, Signature, Template, property_handler_flags,
};
use crate::include::v8_typed_array::{TypedArray, Uint8Array};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::WasmMemoryObject;
use crate::lib::algorithm::clamp;
use crate::lib::math::{isfinite, isfinite_f64, isnan_f64};
use crate::lib::span::span;
use crate::src::api::api::try_to_copy_and_convert_array_to_cpp_buffer_f64;
use crate::src::base::bounds::is_in_range;
use crate::src::base::logging::{
    check, check_eq, check_eq_2, check_eq_3, check_gt, check_not_null, cmp_eq_impl_i32_2, cmp_eq_impl_i32_usize, fatal,
    v8_fatal,
};
use crate::src::base::macros::{Use, use_2};
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::common::globals::{MAX_SAFE_INTEGER, MIN_SAFE_INTEGER};
use crate::src::copies::base::logging::{cmp_eq_impl_isize, cmp_eq_impl_isize_3, cmp_le_impl_f64};
use crate::src::d8::copies::include::v8_fast_api_calls::CFunctionBuilderWithFunctionObject;
use crate::src::d8::d8::{PerIsolateData, Shell};
use crate::src::flags::flags::V8_FLAGS;

macro_rules! check_self_or_throw_fast_options {
    ($return_value:expr, $self:expr, $options:expr) => {
        if $self.is_null() {
            let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new((*$options).isolate));
            crate::include::v8_isolate::Isolate::throw_error::<64, 64>(
                (*$options).isolate,
                rt::literal(b"This method is not defined on objects inheriting from FastCAPI.\0"),
            );
            return $return_value;
        }
    };
    ($_handle_scope:ident, $return_value:expr, $self:expr, $options:expr) => {
        if $self.is_null() {
            let $_handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new((*$options).isolate));
            crate::include::v8_isolate::Isolate::throw_error::<64, 64>(
                (*$options).isolate,
                rt::literal(b"This method is not defined on objects inheriting from FastCAPI.\0"),
            );
            return $return_value;
        }
    };
}
pub(crate) use check_self_or_throw_fast_options;

macro_rules! check_self_or_throw_slow {
    ($self:expr, $info:expr) => {
        if $self.is_null() {
            crate::include::v8_isolate::Isolate::throw_error::<64, 64>(crate::include::v8_function_callback::FunctionCallbackInfo::<crate::include::v8_value::Value>::get_isolate($info), rt::literal(b"This method is not defined on objects inheriting from FastCAPI.\0"));
            return;
        }
    };
}
pub(crate) use check_self_or_throw_slow;

pub const FAST_C_API_TAG: u16 = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FastCApiObject {
    pub fast_call_count: i32,
    pub slow_call_count: i32,
    pub attribute_value: i32,
    pub supports_fp_params: bool,
}

impl FastCApiObject {
    #[inline]
    pub unsafe fn throw_no_fallback_fast_callback(receiver: Local<Object>) -> i32 {
        let mut self_ = Self::unwrap_object(receiver);
        if self_.is_null() {
            self_ = Self::instance();
        }
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let isolate = Isolate::get_current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        rt::object!(context_scope = ContextScope::construct(context));
        Isolate::throw_error::<29, 29>(isolate, rt::literal(b"Exception from fast callback\0"));
        0
    }

    pub unsafe fn throw_no_fallback_fast_callback_plain(p0: usize) -> i32 {
        Self::throw_no_fallback_fast_callback(rt::same_bytes(p0))
    }

    #[inline]
    pub unsafe fn throw_fallback_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        Isolate::throw_error::<29, 29>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"Exception from slow callback\0"),
        );
    }

    #[inline]
    pub unsafe fn copy_string_fast_callback(
        receiver: Local<Object>,
        source: *const FastOneByteString,
        out: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::unwrap_object(receiver);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_uint8_array(Local::<Object>::arrow(&raw const out) as *const Value) {
            Isolate::throw_error::<66, 66>(
                (*options).isolate,
                rt::literal(b"Invalid parameter, the second parameter has to be a a Uint8Array.\0"),
            );
            return;
        }
        let array = out.as_uint8_array();
        if TypedArray::length(Local::<Uint8Array>::arrow(&raw const array) as *mut TypedArray)
            < (*source).length as usize
        {
            Isolate::throw_error::<51, 51>(
                (*options).isolate,
                rt::literal(b"Invalid parameter, destination array is too small.\0"),
            );
            return;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<Uint8Array>::arrow(&raw const array) as *mut ArrayBufferView,
            ))) as *mut u8;
        rt::memcpy(memory as *mut rt::c_void, (*source).data as *const rt::c_void, (*source).length as usize);
    }

    pub unsafe fn copy_string_fast_callback_plain(
        p0: usize,
        p1: *const FastOneByteString,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) {
        Self::copy_string_fast_callback(rt::same_bytes(p0), p1, rt::same_bytes(p2), p3)
    }

    #[inline]
    pub unsafe fn copy_string_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn add_all_fast_callback(
        receiver: Local<Object>,
        arg_i32: i32,
        arg_u32: u32,
        arg_i64: isize,
        arg_u64: usize,
        arg_f32: f32,
        arg_f64: f64,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        arg_i32 as f64 + arg_u32 as f64 + arg_i64 as f64 + arg_u64 as f64 + arg_f32 as f64 + arg_f64
    }

    pub unsafe fn add_all_fast_callback_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: isize,
        p4: usize,
        p5: f32,
        p6: f64,
        p7: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_fast_callback(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, p7)
    }

    #[inline]
    pub unsafe fn add_all_fast_callback_no_options(
        receiver: Local<Object>,
        arg_i32: i32,
        arg_u32: u32,
        arg_i64: isize,
        arg_u64: usize,
        arg_f32: f32,
        arg_f64: f64,
    ) -> f64 {
        let mut self_ = Self::unwrap_object(receiver);
        if self_.is_null() {
            self_ = Self::instance();
        }
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        arg_i32 as f64 + arg_u32 as f64 + arg_i64 as f64 + arg_u64 as f64 + arg_f32 as f64 + arg_f64
    }

    pub unsafe fn add_all_fast_callback_no_options_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: isize,
        p4: usize,
        p5: f32,
        p6: f64,
    ) -> f64 {
        Self::add_all_fast_callback_no_options(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6)
    }

    #[inline]
    pub unsafe fn add_all_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            sum += Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 2
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            sum += Maybe::<isize>::from_just_move(&mut Value::integer_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 3
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
        {
            sum += Maybe::<isize>::from_just_move(&mut Value::integer_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 4
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
        {
            sum += Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)),
                Isolate::get_current_context(isolate),
            ));
        } else {
            sum += f64::NAN;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 5
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 5)))
        {
            sum += Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 5)),
                Isolate::get_current_context(isolate),
            ));
        } else {
            sum += f64::NAN;
        }
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn add_all_sequence_js_array_helper(isolate: *mut Isolate, seq_arg: Local<Array>) -> f64 {
        if V8_FLAGS.fuzzing.to_bool() {
            // TODO(418936518): The code below may trigger deopt. Once deopt support
            // for fast API calls with return values is supported, remove this early
            // return here again.
            return 0.0;
        }
        let mut sum: f64 = 0.0;
        let length = Array::length(Local::<Array>::arrow(&raw const seq_arg));
        if length > 1024 {
            Isolate::throw_error::<53, 53>(
                isolate,
                rt::literal(b"Invalid length of array, must be between 0 and 1024.\0"),
            );
            return sum;
        }
        for i in 0..length {
            let mut maybe_element = Object::get(
                Local::<Array>::arrow(&raw const seq_arg) as *mut Object,
                Isolate::get_current_context(isolate),
                Local::<Value>::from_local_integer(Integer::new_from_unsigned(isolate, i)),
            );
            if maybe_element.is_empty() {
                return sum;
            }
            let element = MaybeLocal::<Value>::to_local_checked(&raw mut maybe_element);
            if Value::is_number(Local::<Value>::arrow(&raw const element)) {
                let value = Number::value(Local::<Number>::arrow(&MaybeLocal::<Number>::to_local_checked(
                    &mut Value::to_number(
                        Local::<Value>::arrow(&raw const element),
                        Isolate::get_current_context(isolate),
                    ),
                )));
                sum += value;
            } else if Value::is_undefined(Local::<Value>::arrow(&raw const element)) {
                // Hole: ignore the element.
            } else {
                Isolate::throw_error::<35, 35>(isolate, rt::literal(b"unexpected element type in JSArray\0"));
                return sum;
            }
        }
        sum
    }

    #[inline]
    pub unsafe fn add_all_sequence_fast_callback(
        receiver: Local<Object>,
        seq_arg: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        if Value::is_uint32_array(Local::<Object>::arrow(&raw const seq_arg) as *const Value) {
            return Self::add_all_typed_array_fast_callback_u32(
                receiver,
                Local::<Value>::from_local_object(seq_arg),
                options,
            );
        }
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_array(Local::<Object>::arrow(&raw const seq_arg) as *const Value) {
            Isolate::throw_error::<50, 50>(
                (*options).isolate,
                rt::literal(b"This method expects an array as a first argument.\0"),
            );
            return 0.0;
        }
        let array = seq_arg.as_array();
        let length = Array::length(Local::<Array>::arrow(&raw const array));
        if length > 1024 {
            Isolate::throw_error::<53, 53>(
                (*options).isolate,
                rt::literal(b"Invalid length of array, must be between 0 and 1024.\0"),
            );
            return 0.0;
        }
        rt::local!(buffer, [f64; 1024]);
        let result = try_to_copy_and_convert_array_to_cpp_buffer_f64(array, buffer as *mut f64, 1024);
        if !result {
            return Self::add_all_sequence_js_array_helper((*options).isolate, array);
        }
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *(buffer as *mut f64).offset(i as isize);
        }
        sum
    }

    pub unsafe fn add_all_sequence_fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::add_all_sequence_fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_sequence_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
            Isolate::throw_error::<42, 42>(isolate, rt::literal(b"This method expects at least 1 arguments.\0"));
            return;
        }
        if Value::is_typed_array(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            Self::add_all_typed_array_slow_callback(info);
            return;
        }
        if Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            Self::add_all_slow_callback(info);
            return;
        }
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if Value::is_undefined(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            let dummy_result: f64 = 0.0;
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, dummy_result),
            );
            return;
        }
        if !Value::is_array(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            Isolate::throw_error::<50, 50>(
                isolate,
                rt::literal(b"This method expects an array as a first argument.\0"),
            );
            return;
        }
        let seq_arg = FunctionCallbackInfo::<Value>::index(info, 0).as_array();
        let sum = Self::add_all_sequence_js_array_helper(isolate, seq_arg);
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_f64(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_typed_array(Local::<Value>::arrow(&raw const typed_array_arg)) {
            Isolate::throw_error::<54, 54>(
                (*options).isolate,
                rt::literal(b"This method expects a TypedArray as a first argument.\0"),
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView,
            ))) as *mut f64;
        let length = ArrayBufferView::byte_length(
            Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView
        ) / size_of::<f64>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i);
        }
        sum
    }

    pub unsafe fn add_all_typed_array_fast_callback_plain_f64(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_typed_array_fast_callback_f64(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_f32(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_typed_array(Local::<Value>::arrow(&raw const typed_array_arg)) {
            Isolate::throw_error::<54, 54>(
                (*options).isolate,
                rt::literal(b"This method expects a TypedArray as a first argument.\0"),
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView,
            ))) as *mut f32;
        let length = ArrayBufferView::byte_length(
            Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView
        ) / size_of::<f32>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn add_all_typed_array_fast_callback_plain_f32(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_typed_array_fast_callback_f32(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_i32(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_typed_array(Local::<Value>::arrow(&raw const typed_array_arg)) {
            Isolate::throw_error::<54, 54>(
                (*options).isolate,
                rt::literal(b"This method expects a TypedArray as a first argument.\0"),
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView,
            ))) as *mut i32;
        let length = ArrayBufferView::byte_length(
            Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView
        ) / size_of::<i32>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn add_all_typed_array_fast_callback_plain_i32(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_typed_array_fast_callback_i32(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_isize(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_typed_array(Local::<Value>::arrow(&raw const typed_array_arg)) {
            Isolate::throw_error::<54, 54>(
                (*options).isolate,
                rt::literal(b"This method expects a TypedArray as a first argument.\0"),
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView,
            ))) as *mut isize;
        let length = ArrayBufferView::byte_length(
            Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView
        ) / size_of::<isize>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn add_all_typed_array_fast_callback_plain_isize(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_typed_array_fast_callback_isize(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_u8(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_typed_array(Local::<Value>::arrow(&raw const typed_array_arg)) {
            Isolate::throw_error::<54, 54>(
                (*options).isolate,
                rt::literal(b"This method expects a TypedArray as a first argument.\0"),
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView,
            ))) as *mut u8;
        let length = ArrayBufferView::byte_length(
            Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView
        );
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn add_all_typed_array_fast_callback_plain_u8(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_typed_array_fast_callback_u8(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_u32(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_typed_array(Local::<Value>::arrow(&raw const typed_array_arg)) {
            Isolate::throw_error::<54, 54>(
                (*options).isolate,
                rt::literal(b"This method expects a TypedArray as a first argument.\0"),
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView,
            ))) as *mut u32;
        let length = ArrayBufferView::byte_length(
            Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView
        ) / size_of::<u32>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn add_all_typed_array_fast_callback_plain_u32(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_typed_array_fast_callback_u32(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_usize(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, 0.0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        if !Value::is_typed_array(Local::<Value>::arrow(&raw const typed_array_arg)) {
            Isolate::throw_error::<54, 54>(
                (*options).isolate,
                rt::literal(b"This method expects a TypedArray as a first argument.\0"),
            );
            return 0.0;
        }
        let memory =
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
                Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView,
            ))) as *mut usize;
        let length = ArrayBufferView::byte_length(
            Local::<TypedArray>::arrow(&typed_array_arg.as_typed_array()) as *mut ArrayBufferView
        ) / size_of::<usize>();
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *memory.add(i) as f64;
        }
        sum
    }

    pub unsafe fn add_all_typed_array_fast_callback_plain_usize(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_typed_array_fast_callback_usize(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn add_all_typed_array_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            Isolate::throw_error::<42, 42>(isolate, rt::literal(b"This method expects at least 1 arguments.\0"));
            return;
        }
        if !Value::is_typed_array(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            Isolate::throw_error::<55, 55>(
                isolate,
                rt::literal(b"This method expects a TypedArray as a second argument.\0"),
            );
            return;
        }
        let typed_array_arg = FunctionCallbackInfo::<Value>::index(info, 0).as_typed_array();
        let length = TypedArray::length(Local::<TypedArray>::arrow(&raw const typed_array_arg));
        let data = BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(Local::<ArrayBufferBase>::arrow(
                &ArrayBufferView::get_buffer(
                    Local::<TypedArray>::arrow(&raw const typed_array_arg) as *mut ArrayBufferView
                ),
            )))
            .0
            .arrow(),
        );
        if Value::is_uint8_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
            || Value::is_int32_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
            || Value::is_uint32_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
            || Value::is_bigint64_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
            || Value::is_big_uint64_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
        {
            let mut sum: isize = 0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if Value::is_uint8_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value) {
                    sum = sum.wrapping_add(*(data as *mut u8).offset(i as isize) as isize);
                } else if Value::is_int32_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum = sum.wrapping_add(*(data as *mut i32).offset(i as isize) as isize);
                } else if Value::is_uint32_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum = sum.wrapping_add(*(data as *mut u32).offset(i as isize) as isize);
                } else if Value::is_bigint64_array(
                    Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value
                ) {
                    sum = sum.wrapping_add(*(data as *mut isize).offset(i as isize));
                } else if Value::is_big_uint64_array(
                    Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value
                ) {
                    sum = sum.wrapping_add(*(data as *mut usize).offset(i as isize) as isize);
                }
                i = i.wrapping_add(1);
            }
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, sum as f64),
            );
        } else if Value::is_float32_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
            || Value::is_float64_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
        {
            let mut sum: f64 = 0.0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if Value::is_float32_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value) {
                    sum += *(data as *mut f32).offset(i as isize) as f64;
                } else if Value::is_float64_array(Local::<TypedArray>::arrow(&raw const typed_array_arg) as *const Value)
                {
                    sum += *(data as *mut f64).offset(i as isize);
                }
                i = i.wrapping_add(1);
            }
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, sum),
            );
        } else {
            Isolate::throw_error::<34, 34>(isolate, rt::literal(b"TypedArray type is not supported.\0"));
            return;
        }
    }

    #[inline]
    pub unsafe fn add32_bit_int_fast_callback(
        receiver: Local<Object>,
        arg_i32: i32,
        arg_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        arg_i32.wrapping_add(arg_u32 as i32)
    }

    pub unsafe fn add32_bit_int_fast_callback_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::add32_bit_int_fast_callback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn add32_bit_int_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            sum += Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn add_all32_bit_int_fast_callback_8_args(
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
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let result = arg1_i32 as isize
            + arg2_i32 as isize
            + arg3_i32 as isize
            + arg4_u32 as isize
            + arg5_u32 as isize
            + arg6_u32 as isize
            + arg7_u32 as isize
            + arg8_u32 as isize;
        if result > 2147483647 {
            return i32::MAX;
        }
        if result < (-2147483647i32 - 1) as isize {
            return -2147483647 - 1;
        }
        result as i32
    }

    pub unsafe fn add_all32_bit_int_fast_callback_8_args_plain(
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
        Self::add_all32_bit_int_fast_callback_8_args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, p7, p8, p9)
    }

    #[inline]
    pub unsafe fn add_all32_bit_int_fast_callback_6_args(
        receiver: Local<Object>,
        arg1_i32: i32,
        arg2_i32: i32,
        arg3_i32: i32,
        arg4_u32: u32,
        arg5_u32: u32,
        arg6_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let result = arg1_i32 as isize
            + arg2_i32 as isize
            + arg3_i32 as isize
            + arg4_u32 as isize
            + arg5_u32 as isize
            + arg6_u32 as isize;
        if result > 2147483647 {
            return i32::MAX;
        }
        if result < (-2147483647i32 - 1) as isize {
            return -2147483647 - 1;
        }
        result as i32
    }

    pub unsafe fn add_all32_bit_int_fast_callback_6_args_plain(
        p0: usize,
        p1: i32,
        p2: i32,
        p3: i32,
        p4: u32,
        p5: u32,
        p6: u32,
        p7: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::add_all32_bit_int_fast_callback_6_args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, p7)
    }

    #[inline]
    pub unsafe fn add_all32_bit_int_fast_callback_5_args(
        receiver: Local<Object>,
        arg1_i32: i32,
        arg2_i32: i32,
        arg3_i32: i32,
        arg4_u32: u32,
        arg5_u32: u32,
        options: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::add_all32_bit_int_fast_callback_6_args(
            receiver, arg1_i32, arg2_i32, arg3_i32, arg4_u32, arg5_u32, 0, options,
        )
    }

    pub unsafe fn add_all32_bit_int_fast_callback_5_args_plain(
        p0: usize,
        p1: i32,
        p2: i32,
        p3: i32,
        p4: u32,
        p5: u32,
        p6: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::add_all32_bit_int_fast_callback_5_args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6)
    }

    #[inline]
    pub unsafe fn add_all32_bit_int_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            sum += Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            sum += Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 2
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            sum += Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 3
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
        {
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 4
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
        {
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 5
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 5)))
        {
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 5)),
                context,
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 7
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 6)))
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 7)))
        {
            // info[6] and info[7] only get handled together, because we want to
            // have functions in the list of overloads with 6 parameters and with 8
            // parameters, but not with 7 parameters.
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 6)),
                context,
            )) as f64;
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 7)),
                context,
            )) as f64;
        }
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn add_all_annotate_fast_callback(
        receiver: Local<Object>,
        arg_i32: i32,
        arg_u32: u32,
        arg_i64: isize,
        arg_u64: usize,
        options: *mut FastApiCallbackOptions,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        arg_i32 as f64 + arg_u32 as f64 + arg_i64 as f64 + arg_u64 as f64
    }

    pub unsafe fn add_all_annotate_fast_callback_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: isize,
        p4: usize,
        p5: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::add_all_annotate_fast_callback(rt::same_bytes(p0), p1, p2, p3, p4, p5)
    }

    #[inline]
    pub unsafe fn add_all_annotate_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            sum += Maybe::<i32>::from_just_move(&mut Value::int32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 2
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            sum += Maybe::<u32>::from_just_move(&mut Value::uint32_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 3
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)))
        {
            sum += Maybe::<isize>::from_just_move(&mut Value::integer_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 3)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        if FunctionCallbackInfo::<Value>::length(info) > 4
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)))
        {
            sum += Maybe::<isize>::from_just_move(&mut Value::integer_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 4)),
                Isolate::get_current_context(isolate),
            )) as f64;
        }
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(isolate, sum),
        );
    }

    #[inline]
    pub unsafe fn enforce_range_compare_i32(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: i32,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(real_arg)
        {
            return false;
        }
        rt::f64_to_i32(real_arg) == checked_arg
    }

    pub unsafe fn enforce_range_compare_plain_i32(
        p0: usize,
        p1: f64,
        p2: i32,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::enforce_range_compare_i32(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn enforce_range_compare_isize(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: isize,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(real_arg)
        {
            return false;
        }
        rt::f64_to_isize(real_arg) == checked_arg
    }

    pub unsafe fn enforce_range_compare_plain_isize(
        p0: usize,
        p1: f64,
        p2: isize,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::enforce_range_compare_isize(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn enforce_range_compare_u32(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: u32,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<u32, f64>,
            0,
            DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
        >(real_arg)
        {
            return false;
        }
        rt::f64_to_u32(real_arg) == checked_arg
    }

    pub unsafe fn enforce_range_compare_plain_u32(
        p0: usize,
        p1: f64,
        p2: u32,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::enforce_range_compare_u32(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn enforce_range_compare_usize(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: usize,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<usize, f64>,
            0,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(real_arg)
        {
            return false;
        }
        rt::f64_to_usize(real_arg) == checked_arg
    }

    pub unsafe fn enforce_range_compare_plain_usize(
        p0: usize,
        p1: f64,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::enforce_range_compare_usize(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_i32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                Isolate::get_current_context(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: i32 = 0;
            if FunctionCallbackInfo::<Value>::length(info) > 1
                && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::from_just_move(&mut Value::number_value(
                    Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                    Isolate::get_current_context(isolate),
                ));
                if is_value_in_range_for_numeric_type::<
                    f64,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<i32, f64>,
                    0,
                    DstRangeRelationToSrcRangeImpl<i32, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_i32(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::set_bool(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                rt::f64_to_i32(real_arg) == checked_arg,
            );
        } else {
            Isolate::throw_error::<23, 23>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Argument out of range.\0"),
            );
        }
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_isize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                Isolate::get_current_context(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: isize = 0;
            if FunctionCallbackInfo::<Value>::length(info) > 1
                && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::from_just_move(&mut Value::number_value(
                    Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                    Isolate::get_current_context(isolate),
                ));
                if is_value_in_range_for_numeric_type::<
                    f64,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<isize, f64>,
                    0,
                    DstRangeRelationToSrcRangeImpl<isize, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_isize(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::set_bool(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                rt::f64_to_isize(real_arg) == checked_arg,
            );
        } else {
            Isolate::throw_error::<23, 23>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Argument out of range.\0"),
            );
        }
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_u32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                Isolate::get_current_context(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<u32, f64>,
            0,
            DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: u32 = 0;
            if FunctionCallbackInfo::<Value>::length(info) > 1
                && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::from_just_move(&mut Value::number_value(
                    Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                    Isolate::get_current_context(isolate),
                ));
                if is_value_in_range_for_numeric_type::<
                    f64,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<u32, f64>,
                    0,
                    DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_u32(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::set_bool(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                rt::f64_to_u32(real_arg) == checked_arg,
            );
        } else {
            Isolate::throw_error::<23, 23>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Argument out of range.\0"),
            );
        }
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_usize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 0
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
                Isolate::get_current_context(isolate),
            ));
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<usize, f64>,
            0,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: usize = 0;
            if FunctionCallbackInfo::<Value>::length(info) > 1
                && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
            {
                let checked_arg_as_double = Maybe::<f64>::from_just_move(&mut Value::number_value(
                    Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                    Isolate::get_current_context(isolate),
                ));
                if is_value_in_range_for_numeric_type::<
                    f64,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<usize, f64>,
                    0,
                    DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_usize(checked_arg_as_double);
                }
            }
            ReturnValue::<Value>::set_bool(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                rt::f64_to_usize(real_arg) == checked_arg,
            );
        } else {
            Isolate::throw_error::<23, 23>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Argument out of range.\0"),
            );
        }
    }

    #[inline]
    pub unsafe fn clamp_compare_compute_i32(in_range: bool, real_arg: f64, mut checked_arg: i32) -> f64 {
        if V8_FLAGS.fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: i32 = i32::MIN;
            let mut upper_bound: i32 = i32::MAX;
            if (lower_bound as f64) < MIN_SAFE_INTEGER {
                lower_bound = rt::f64_to_i32(MIN_SAFE_INTEGER);
            }
            if upper_bound as f64 > MAX_SAFE_INTEGER {
                upper_bound = rt::f64_to_i32(MAX_SAFE_INTEGER);
            }
            check!(!isnan_f64(real_arg), c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                check_eq!(lower_bound, checked_arg, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                check_eq!(upper_bound, checked_arg, c"upper_bound == checked_arg");
            } else {
                fatal!(c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = cmp_le_impl_f64(diff, 0.5);
                rt::check!(_cmp, v8_fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    // Check if rounding towards nearest even number happened.
                    check_eq!(0, checked_arg % 2, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                check_eq!(rt::f64_to_i32(real_arg), checked_arg, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn clamp_compare_compute_isize(in_range: bool, real_arg: f64, mut checked_arg: isize) -> f64 {
        if V8_FLAGS.fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: isize = isize::MIN;
            let mut upper_bound: isize = isize::MAX;
            if (lower_bound as f64) < MIN_SAFE_INTEGER {
                lower_bound = rt::f64_to_isize(MIN_SAFE_INTEGER);
            }
            if upper_bound as f64 > MAX_SAFE_INTEGER {
                upper_bound = rt::f64_to_isize(MAX_SAFE_INTEGER);
            }
            check!(!isnan_f64(real_arg), c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                let _cmp = cmp_eq_impl_isize(lower_bound, checked_arg);
                rt::check!(_cmp, v8_fatal, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                let _cmp = cmp_eq_impl_isize(upper_bound, checked_arg);
                rt::check!(_cmp, v8_fatal, c"upper_bound == checked_arg");
            } else {
                fatal!(c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = cmp_le_impl_f64(diff, 0.5);
                rt::check!(_cmp, v8_fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    // Check if rounding towards nearest even number happened.
                    let _cmp = cmp_eq_impl_isize_3(0, checked_arg % 2);
                    rt::check!(_cmp, v8_fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                let _cmp = cmp_eq_impl_isize(rt::f64_to_isize(real_arg), checked_arg);
                rt::check!(_cmp, v8_fatal, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn clamp_compare_compute_u32(in_range: bool, real_arg: f64, mut checked_arg: u32) -> f64 {
        if V8_FLAGS.fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: u32 = u32::MIN;
            let mut upper_bound: u32 = u32::MAX;
            if (lower_bound as f64) < MIN_SAFE_INTEGER {
                lower_bound = rt::f64_to_u32(MIN_SAFE_INTEGER);
            }
            if upper_bound as f64 > MAX_SAFE_INTEGER {
                upper_bound = rt::f64_to_u32(MAX_SAFE_INTEGER);
            }
            check!(!isnan_f64(real_arg), c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                check_eq_2!(lower_bound, checked_arg, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                check_eq_2!(upper_bound, checked_arg, c"upper_bound == checked_arg");
            } else {
                fatal!(c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = cmp_le_impl_f64(diff, 0.5);
                rt::check!(_cmp, v8_fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    // Check if rounding towards nearest even number happened.
                    let _cmp = cmp_eq_impl_i32_2(0, checked_arg % 2);
                    rt::check!(_cmp, v8_fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                check_eq_2!(rt::f64_to_u32(real_arg), checked_arg, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn clamp_compare_compute_usize(in_range: bool, real_arg: f64, mut checked_arg: usize) -> f64 {
        if V8_FLAGS.fuzzing.to_bool() {
            return checked_arg as f64;
        }
        if !in_range {
            let mut lower_bound: usize = usize::MIN;
            let mut upper_bound: usize = usize::MAX;
            if (lower_bound as f64) < MIN_SAFE_INTEGER {
                lower_bound = rt::f64_to_usize(MIN_SAFE_INTEGER);
            }
            if upper_bound as f64 > MAX_SAFE_INTEGER {
                upper_bound = rt::f64_to_usize(MAX_SAFE_INTEGER);
            }
            check!(!isnan_f64(real_arg), c"!std::isnan(real_arg)");
            if real_arg < lower_bound as f64 {
                check_eq_3!(lower_bound, checked_arg, c"lower_bound == checked_arg");
            } else if real_arg > upper_bound as f64 {
                check_eq_3!(upper_bound, checked_arg, c"upper_bound == checked_arg");
            } else {
                fatal!(c"Expected value to be out of range.");
            }
        } else if !isnan_f64(real_arg) {
            if real_arg != checked_arg as f64 {
                // Check if rounding towards nearest even number happened.
                let diff: f64 = rt::math::fabs(real_arg - checked_arg as f64);
                let _cmp = cmp_le_impl_f64(diff, 0.5);
                rt::check!(_cmp, v8_fatal, c"diff <= 0.5");
                if diff == 0.0 {
                    // Check if rounding towards nearest even number happened.
                    let _cmp = cmp_eq_impl_i32_usize(0, checked_arg % 2);
                    rt::check!(_cmp, v8_fatal, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                check_eq_3!(rt::f64_to_usize(real_arg), checked_arg, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn clamp_compare<IntegerT: Copy>(
        receiver: Local<Object>,
        in_range: bool,
        real_arg: f64,
        checked_arg: IntegerT,
        options: *mut FastApiCallbackOptions,
    ) -> f64
    where
        Self: ClampCompareCompute<IntegerT>,
    {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let result = <Self as ClampCompareCompute<IntegerT>>::clamp_compare_compute(in_range, real_arg, checked_arg);
        result
    }

    pub unsafe fn clamp_compare_plain_i32(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: i32,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::clamp_compare::<i32>(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    pub unsafe fn clamp_compare_plain_isize(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: isize,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::clamp_compare::<isize>(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    pub unsafe fn clamp_compare_plain_u32(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: u32,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::clamp_compare::<u32>(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    pub unsafe fn clamp_compare_plain_usize(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: usize,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::clamp_compare::<usize>(rt::same_bytes(p0), p1, p2, p3, p4)
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_i32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                Isolate::get_current_context(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::length(info) > 2
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            checked_arg_dbl =
                Number::value(Local::<Number>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2).as_number()));
        }
        let in_range = Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            && Value::boolean_value(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)), isolate)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<i32, f64>,
                0,
                DstRangeRelationToSrcRangeImpl<i32, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<i32, f64>,
                0,
                DstRangeRelationToSrcRangeImpl<i32, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: i32 = i32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_i32(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_i32(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, result),
            );
        } else {
            let clamped: i32 = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: i32 = i32::MIN;
                let mut upper_bound: i32 = i32::MAX;
                if (lower_bound as f64) < MIN_SAFE_INTEGER {
                    lower_bound = rt::f64_to_i32(MIN_SAFE_INTEGER);
                }
                if upper_bound as f64 > MAX_SAFE_INTEGER {
                    upper_bound = rt::f64_to_i32(MAX_SAFE_INTEGER);
                }
                rt::f64_to_i32(*clamp::<f64>(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_i32(isolate, clamped),
            );
        }
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_isize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                Isolate::get_current_context(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::length(info) > 2
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            checked_arg_dbl =
                Number::value(Local::<Number>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2).as_number()));
        }
        let in_range = Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            && Value::boolean_value(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)), isolate)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                0,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                0,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: isize = isize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_isize(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_isize(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, result),
            );
        } else {
            let clamped: isize = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: isize = isize::MIN;
                let mut upper_bound: isize = isize::MAX;
                if (lower_bound as f64) < MIN_SAFE_INTEGER {
                    lower_bound = rt::f64_to_isize(MIN_SAFE_INTEGER);
                }
                if upper_bound as f64 > MAX_SAFE_INTEGER {
                    upper_bound = rt::f64_to_isize(MAX_SAFE_INTEGER);
                }
                rt::f64_to_isize(*clamp::<f64>(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, clamped as f64),
            );
        }
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_u32(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                Isolate::get_current_context(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::length(info) > 2
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            checked_arg_dbl =
                Number::value(Local::<Number>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2).as_number()));
        }
        let in_range = Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            && Value::boolean_value(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)), isolate)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<u32, f64>,
                0,
                DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<u32, f64>,
                0,
                DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: u32 = u32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_u32(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_u32(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, result),
            );
        } else {
            let clamped: u32 = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: u32 = u32::MIN;
                let mut upper_bound: u32 = u32::MAX;
                if (lower_bound as f64) < MIN_SAFE_INTEGER {
                    lower_bound = rt::f64_to_u32(MIN_SAFE_INTEGER);
                }
                if upper_bound as f64 > MAX_SAFE_INTEGER {
                    upper_bound = rt::f64_to_u32(MAX_SAFE_INTEGER);
                }
                rt::f64_to_u32(*clamp::<f64>(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_u32(isolate, clamped),
            );
        }
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_usize(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if FunctionCallbackInfo::<Value>::length(info) > 1
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            real_arg = Maybe::<f64>::from_just_move(&mut Value::number_value(
                Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)),
                Isolate::get_current_context(isolate),
            ));
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if FunctionCallbackInfo::<Value>::length(info) > 2
            && Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2)))
        {
            checked_arg_dbl =
                Number::value(Local::<Number>::arrow(&FunctionCallbackInfo::<Value>::index(info, 2).as_number()));
        }
        let in_range = Value::is_boolean(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
            && Value::boolean_value(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)), isolate)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<usize, f64>,
                0,
                DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                f64,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<usize, f64>,
                0,
                DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: usize = usize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_usize(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_usize(in_range, real_arg, checked_arg);
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, result),
            );
        } else {
            let clamped: usize = if isnan_f64(checked_arg_dbl) || isnan_f64(real_arg) {
                0
            } else {
                let mut lower_bound: usize = usize::MIN;
                let mut upper_bound: usize = usize::MAX;
                if (lower_bound as f64) < MIN_SAFE_INTEGER {
                    lower_bound = rt::f64_to_usize(MIN_SAFE_INTEGER);
                }
                if upper_bound as f64 > MAX_SAFE_INTEGER {
                    upper_bound = rt::f64_to_usize(MAX_SAFE_INTEGER);
                }
                rt::f64_to_usize(*clamp::<f64>(&raw const real_arg, &(lower_bound as f64), &(upper_bound as f64)))
            };
            ReturnValue::<Value>::set_local::<Number>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                Number::make_f64(isolate, clamped as f64),
            );
        }
    }

    #[inline]
    pub unsafe fn check_restricted_float32_fast_callback(
        receiver: Local<Object>,
        param: f32,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        check!(isfinite(param), c"std::isfinite(param)");
    }

    pub unsafe fn check_restricted_float32_fast_callback_plain(p0: usize, p1: f32, p2: *mut FastApiCallbackOptions) {
        Self::check_restricted_float32_fast_callback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn check_restricted_float64_fast_callback(
        receiver: Local<Object>,
        param: f64,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        check!(isfinite_f64(param), c"std::isfinite(param)");
    }

    pub unsafe fn check_restricted_float64_fast_callback_plain(p0: usize, p1: f64, p2: *mut FastApiCallbackOptions) {
        Self::check_restricted_float64_fast_callback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn check_restricted_float32_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<27, 27>(isolate, rt::literal(b"Argument must be a number.\0"));
            return;
        }
        let param = Maybe::<f64>::from_just_move(&mut Value::number_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(isolate),
        )) as f32;
        if !isfinite(param) {
            Isolate::throw_error::<34, 34>(isolate, rt::literal(b"Argument must be a finite number.\0"));
        }
    }

    #[inline]
    pub unsafe fn check_restricted_float64_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<27, 27>(isolate, rt::literal(b"Argument must be a number.\0"));
            return;
        }
        let param = Maybe::<f64>::from_just_move(&mut Value::number_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(isolate),
        ));
        if !isfinite_f64(param) {
            Isolate::throw_error::<34, 34>(isolate, rt::literal(b"Argument must be a finite number.\0"));
        }
    }

    #[inline]
    pub unsafe fn is_fast_c_api_object_fast_callback(
        receiver: Local<Object>,
        arg: Local<Value>,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, false, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        if !Value::is_object(Local::<Value>::arrow(&raw const arg)) {
            return false;
        }
        let object = arg.as_();
        if !Self::is_valid_api_object(object) {
            return false;
        }
        let isolate = (*options).isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        FunctionTemplate::is_leaf_template_for_api_object(
            Local::<FunctionTemplate>::arrow(&PerIsolateData::get_test_api_object_ctor(PerIsolateData::get(isolate))),
            Local::<Value>::from_local_object(object),
        )
    }

    pub unsafe fn is_fast_c_api_object_fast_callback_plain(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::is_fast_c_api_object_fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn is_fast_c_api_object_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut result = false;
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            Isolate::throw_error::<54, 54>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"is_valid_api_object should be called with an argument\0"),
            );
            return;
        }
        if Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0))) {
            let object = FunctionCallbackInfo::<Value>::index(info, 0).as_();
            if !Self::is_valid_api_object(object) {
                result = false;
            } else {
                result = FunctionTemplate::is_leaf_template_for_api_object(
                    Local::<FunctionTemplate>::arrow(&PerIsolateData::get_test_api_object_ctor(PerIsolateData::get(
                        FunctionCallbackInfo::<Value>::get_isolate(info),
                    ))),
                    Local::<Value>::from_local_object(object),
                );
            }
        }
        ReturnValue::<Value>::set_bool(&mut FunctionCallbackInfo::<Value>::get_return_value(info), result);
    }

    #[inline]
    pub unsafe fn call_to_number_fast_callback(
        receiver: Local<Object>,
        arg: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::unwrap_object(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::throw_error::<64, 64>(
                (*options).isolate,
                rt::literal(b"This method is not defined on objects inheriting from FastCAPI.\0"),
            );
            return;
        }
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
        use_2!(Use::new::<MaybeLocal<Number>>(&mut Value::to_number(
            Local::<Object>::arrow(&raw const arg) as *const Value,
            Isolate::get_current_context((*options).isolate)
        )));
    }

    pub unsafe fn call_to_number_fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::call_to_number_fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), p2)
    }

    #[inline]
    pub unsafe fn call_to_number_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if FunctionCallbackInfo::<Value>::length(info) < 1 {
            Isolate::throw_error::<54, 54>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"is_valid_api_object should be called with an argument\0"),
            );
            return;
        }
        use_2!(Use::new::<MaybeLocal<Number>>(&mut Value::to_number(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info))
        )));
    }

    #[inline]
    pub unsafe fn test_wasm_memory_fast_callback(
        receiver: Local<Object>,
        address: u32,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(_handle_scope, false, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        if V8_FLAGS.fuzzing.to_bool() {
            return true;
        }
        let isolate = Isolate::get_current();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = Isolate::get_current_context(isolate);
        let mem_string = MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
            isolate,
            c"wasm_memory".as_ptr(),
            NewStringType::Normal,
            -1,
        ));
        let mut mem = Local::<Value>::new();
        if !MaybeLocal::<Value>::to_local(
            &Object::get(Local::<Object>::arrow(&raw const receiver), context, Local::<Value>::from_local(mem_string)),
            &raw mut mem,
        ) {
            Isolate::throw_error::<78, 78>(
                isolate,
                rt::literal(b"wasm_memory was used when the WebAssembly.Memory was not set on the receiver.\0"),
            );
            return true;
        }
        if !Value::is_wasm_memory_object(Local::<Value>::arrow(&raw const mem)) {
            Isolate::throw_error::<57, 57>(
                isolate,
                rt::literal(b"wasm_memory property is not a WebAssembly.Memory object.\0"),
            );
            return true;
        }
        let wasm_memory = mem.as_wasm_memory_object();
        let buffer = WasmMemoryObject::get_buffer(Local::<WasmMemoryObject>::arrow(&raw const wasm_memory));
        if address as usize >= ArrayBufferBase::byte_length(Local::<ArrayBufferBase>::arrow(&raw const buffer)) {
            Isolate::throw_error::<39, 39>(isolate, rt::literal(b"Address out of bounds for Wasm memory.\0"));
            return true;
        }
        *(ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&raw const buffer)) as *mut u8)
            .offset(address as isize) = 42;
        true
    }

    pub unsafe fn test_wasm_memory_fast_callback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) -> bool {
        Self::test_wasm_memory_fast_callback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn test_wasm_memory_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        Isolate::throw_error::<32, 32>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"should be unreachable from wasm\0"),
        );
    }

    #[inline]
    pub unsafe fn assert_is_external(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        let value = FunctionCallbackInfo::<Value>::index(info, 0);
        if !Value::is_external(Local::<Value>::arrow(&raw const value)) {
            Isolate::throw_error::<25, 25>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get an external.\0"),
            );
        }
    }

    #[inline]
    pub unsafe fn get_pointer_fast_callback(
        receiver: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(std::ptr::null_mut::<rt::c_void>(), self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        if V8_FLAGS.fuzzing.to_bool() {
            return std::ptr::null_mut::<rt::c_void>();
        }
        self_ as *mut rt::c_void
    }

    pub unsafe fn get_pointer_fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> *mut rt::c_void {
        Self::get_pointer_fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn get_pointer_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if V8_FLAGS.fuzzing.to_bool() {
            ReturnValue::<Value>::set_local::<Primitive>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                null(isolate),
            );
            return;
        }
        ReturnValue::<Value>::set_local::<External>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            External::make(isolate, self_ as *mut rt::c_void, FAST_API_POINTER_TAG),
        );
    }

    #[inline]
    pub unsafe fn get_null_pointer_fast_callback(
        receiver: Local<Object>,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(std::ptr::null_mut::<rt::c_void>(), self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        std::ptr::null_mut::<rt::c_void>()
    }

    pub unsafe fn get_null_pointer_fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> *mut rt::c_void {
        Self::get_null_pointer_fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn get_null_pointer_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        ReturnValue::<Value>::set_local::<Primitive>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            null(isolate),
        );
    }

    #[inline]
    pub unsafe fn pass_pointer_fast_callback(
        receiver: Local<Object>,
        pointer: *mut rt::c_void,
        options: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(std::ptr::null_mut::<rt::c_void>(), self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        pointer
    }

    pub unsafe fn pass_pointer_fast_callback_plain(
        p0: usize,
        p1: *mut rt::c_void,
        p2: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        Self::pass_pointer_fast_callback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn pass_pointer_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::length(info) != 1 {
            Isolate::throw_error::<43, 43>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid number of arguments, expected one.\0"),
            );
            return;
        }
        let maybe_external = FunctionCallbackInfo::<Value>::index(info, 0).as__2();
        if Value::is_null(Local::<Value>::arrow(&raw const maybe_external)) {
            ReturnValue::<Value>::set_local::<Value>(
                &mut FunctionCallbackInfo::<Value>::get_return_value(info),
                maybe_external,
            );
            return;
        }
        if !Value::is_external(Local::<Value>::arrow(&raw const maybe_external)) {
            Isolate::throw_error::<25, 25>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get an external.\0"),
            );
            return;
        }
        let external = FunctionCallbackInfo::<Value>::index(info, 0).as_external();
        ReturnValue::<Value>::set_local::<External>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            external,
        );
    }

    #[inline]
    pub unsafe fn compare_pointers_fast_callback(
        receiver: Local<Object>,
        pointer_a: *mut rt::c_void,
        pointer_b: *mut rt::c_void,
        options: *mut FastApiCallbackOptions,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(false, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        pointer_a == pointer_b
    }

    pub unsafe fn compare_pointers_fast_callback_plain(
        p0: usize,
        p1: *mut rt::c_void,
        p2: *mut rt::c_void,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::compare_pointers_fast_callback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn compare_pointers_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::length(info) != 2 {
            Isolate::throw_error::<43, 43>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid number of arguments, expected two.\0"),
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::index(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::index(info, 1);
        let pointer_a: *mut rt::c_void = if Value::is_null(Local::<Value>::arrow(&raw const value_a)) {
            std::ptr::null_mut::<rt::c_void>()
        } else if Value::is_external(Local::<Value>::arrow(&raw const value_a)) {
            External::value(Local::<External>::arrow(&value_a.as_external()), FAST_API_POINTER_TAG)
        } else {
            Isolate::throw_error::<44, 44>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get an external as first parameter.\0"),
            );
            return;
        };
        let pointer_b: *mut rt::c_void = if Value::is_null(Local::<Value>::arrow(&raw const value_b)) {
            std::ptr::null_mut::<rt::c_void>()
        } else if Value::is_external(Local::<Value>::arrow(&raw const value_b)) {
            External::value(Local::<External>::arrow(&value_b.as_external()), FAST_API_POINTER_TAG)
        } else {
            Isolate::throw_error::<45, 45>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get an external as second parameter.\0"),
            );
            return;
        };
        ReturnValue::<Value>::set_bool(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            pointer_a == pointer_b,
        );
    }

    #[inline]
    pub unsafe fn sum_int64_fast_callback(
        receiver: Local<Object>,
        a: isize,
        b: isize,
        options: *mut FastApiCallbackOptions,
    ) -> isize {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        a.wrapping_add(b)
    }

    pub unsafe fn sum_int64_fast_callback_plain(
        p0: usize,
        p1: isize,
        p2: isize,
        p3: *mut FastApiCallbackOptions,
    ) -> isize {
        Self::sum_int64_fast_callback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn convert_isize(value: f64, out_result: *mut isize) -> bool {
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(value)
        {
            return false;
        }
        *out_result = rt::f64_to_isize(value);
        true
    }

    #[inline]
    pub unsafe fn convert_usize(value: f64, out_result: *mut usize) -> bool {
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<usize, f64>,
            0,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(value)
        {
            return false;
        }
        *out_result = rt::f64_to_usize(value);
        true
    }

    #[inline]
    pub unsafe fn sum_int64_as_number_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::length(info) != 2 {
            Isolate::throw_error::<43, 43>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid number of arguments, expected two.\0"),
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::index(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::index(info, 1);
        if !Value::is_number(Local::<Value>::arrow(&raw const value_a)) {
            Isolate::throw_error::<41, 41>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a number as first parameter.\0"),
            );
            return;
        }
        let mut a: isize = 0;
        if !Self::convert_isize(Number::value(Local::<Number>::arrow(&value_a.as_number())), &raw mut a) {
            Isolate::throw_error::<38, 38>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"First number is out of int64_t range.\0"),
            );
            return;
        }
        if !Value::is_number(Local::<Value>::arrow(&raw const value_b)) {
            Isolate::throw_error::<42, 42>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a number as second parameter.\0"),
            );
            return;
        }
        let mut b: isize = 0;
        if !Self::convert_isize(Number::value(Local::<Number>::arrow(&value_b.as_number())), &raw mut b) {
            Isolate::throw_error::<39, 39>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Second number is out of int64_t range.\0"),
            );
            return;
        }
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(isolate, a.wrapping_add(b) as f64),
        );
    }

    #[inline]
    pub unsafe fn sum_int64_as_bigint_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::length(info) != 2 {
            Isolate::throw_error::<43, 43>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid number of arguments, expected two.\0"),
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::index(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::index(info, 1);
        let a: isize = if Value::is_bigint(Local::<Value>::arrow(&raw const value_a)) {
            BigInt::int64_value(Local::<BigInt>::arrow(&value_a.as_bigint()), std::ptr::null_mut::<bool>())
        } else {
            Isolate::throw_error::<41, 41>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a BigInt as first parameter.\0"),
            );
            return;
        };
        let b: isize = if Value::is_bigint(Local::<Value>::arrow(&raw const value_b)) {
            BigInt::int64_value(Local::<BigInt>::arrow(&value_b.as_bigint()), std::ptr::null_mut::<bool>())
        } else {
            Isolate::throw_error::<42, 42>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a BigInt as second parameter.\0"),
            );
            return;
        };
        ReturnValue::<Value>::set_local::<BigInt>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            BigInt::make(isolate, a.wrapping_add(b)),
        );
    }

    #[inline]
    pub unsafe fn sum_uint64_fast_callback(
        receiver: Local<Object>,
        a: usize,
        b: usize,
        options: *mut FastApiCallbackOptions,
    ) -> usize {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        // This CHECK here is unnecessary, but it keeps this function from getting
        // merged with `sumInt64FastCallback`. There is a test which relies on
        // `sumUint64FastCallback` and `sumInt64FastCallback` being different call
        // targets.
        check_gt!((*self_).fast_call_count, 0, c"self->fast_call_count_ > 0");
        a.wrapping_add(b)
    }

    pub unsafe fn sum_uint64_fast_callback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) -> usize {
        Self::sum_uint64_fast_callback(rt::same_bytes(p0), p1, p2, p3)
    }

    #[inline]
    pub unsafe fn sum_uint64_as_number_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::length(info) != 2 {
            Isolate::throw_error::<43, 43>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid number of arguments, expected two.\0"),
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::index(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::index(info, 1);
        if !Value::is_number(Local::<Value>::arrow(&raw const value_a)) {
            Isolate::throw_error::<41, 41>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a number as first parameter.\0"),
            );
            return;
        }
        let mut a: usize = 0;
        if !Self::convert_usize(Number::value(Local::<Number>::arrow(&value_a.as_number())), &raw mut a) {
            Isolate::throw_error::<39, 39>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"First number is out of uint64_t range.\0"),
            );
            return;
        }
        if !Value::is_number(Local::<Value>::arrow(&raw const value_b)) {
            Isolate::throw_error::<42, 42>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a number as second parameter.\0"),
            );
            return;
        }
        let mut b: usize = 0;
        if !Self::convert_usize(Number::value(Local::<Number>::arrow(&value_b.as_number())), &raw mut b) {
            Isolate::throw_error::<40, 40>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Second number is out of uint64_t range.\0"),
            );
            return;
        }
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_f64(isolate, a.wrapping_add(b) as f64),
        );
    }

    #[inline]
    pub unsafe fn sum_uint64_as_bigint_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::length(info) != 2 {
            Isolate::throw_error::<43, 43>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Invalid number of arguments, expected two.\0"),
            );
            return;
        }
        let value_a = FunctionCallbackInfo::<Value>::index(info, 0);
        let value_b = FunctionCallbackInfo::<Value>::index(info, 1);
        let a: usize = if Value::is_bigint(Local::<Value>::arrow(&raw const value_a)) {
            BigInt::uint64_value(Local::<BigInt>::arrow(&value_a.as_bigint()), std::ptr::null_mut::<bool>())
        } else {
            Isolate::throw_error::<41, 41>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a BigInt as first parameter.\0"),
            );
            return;
        };
        let b: usize = if Value::is_bigint(Local::<Value>::arrow(&raw const value_b)) {
            BigInt::uint64_value(Local::<BigInt>::arrow(&value_b.as_bigint()), std::ptr::null_mut::<bool>())
        } else {
            Isolate::throw_error::<42, 42>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"Did not get a BigInt as second parameter.\0"),
            );
            return;
        };
        ReturnValue::<Value>::set_local::<BigInt>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            BigInt::new_from_unsigned(isolate, a.wrapping_add(b)),
        );
    }

    #[inline]
    pub unsafe fn attribute_getter_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        ReturnValue::<Value>::set_i32(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            (*self_).attribute_value,
        );
    }

    #[inline]
    pub unsafe fn attribute_getter_fast_callback(receiver: Local<Object>, options: *mut FastApiCallbackOptions) -> i32 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        (*self_).attribute_value
    }

    pub unsafe fn attribute_getter_fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> i32 {
        Self::attribute_getter_fast_callback(rt::same_bytes(p0), p1)
    }

    #[inline]
    pub unsafe fn attribute_setter_slow_callback(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        (*self_).slow_call_count = (*self_).slow_call_count.wrapping_add(1);
        if FunctionCallbackInfo::<Value>::length(info) < 1
            || !Value::is_number(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<47, 47>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"The attribute requires a number as a new value\0"),
            );
            return;
        }
        let double_val = Maybe::<f64>::from_just_move(&mut Value::number_value(
            Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)),
            Isolate::get_current_context(FunctionCallbackInfo::<Value>::get_isolate(info)),
        ));
        if !is_value_in_range_for_numeric_type::<
            f64,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            0,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(double_val)
        {
            Isolate::throw_error::<49, 49>(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                rt::literal(b"New value of attribute is not within int32 range\0"),
            );
            return;
        }
        (*self_).attribute_value = rt::f64_to_i32(double_val);
    }

    #[inline]
    pub unsafe fn attribute_setter_fast_callback(
        receiver: Local<Object>,
        value: i32,
        options: *mut FastApiCallbackOptions,
    ) {
        let self_ = Self::unwrap_object(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new((*options).isolate));
            Isolate::throw_error::<64, 64>(
                (*options).isolate,
                rt::literal(b"This method is not defined on objects inheriting from FastCAPI.\0"),
            );
            return;
        }
        (*self_).fast_call_count = (*self_).fast_call_count.wrapping_add(1);
        (*self_).attribute_value = value;
    }

    pub unsafe fn attribute_setter_fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::attribute_setter_fast_callback(rt::same_bytes(p0), p1, p2)
    }

    #[inline]
    pub unsafe fn fast_call_count_with_info(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_i32(FunctionCallbackInfo::<Value>::get_isolate(info), (*self_).fast_call_count()),
        );
    }

    #[inline]
    pub unsafe fn slow_call_count_with_info(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        ReturnValue::<Value>::set_local::<Number>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            Number::make_i32(FunctionCallbackInfo::<Value>::get_isolate(info), (*self_).slow_call_count()),
        );
    }

    #[inline]
    pub unsafe fn reset_counts_with_info(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        Self::reset_counts(self_);
        ReturnValue::<Value>::set_local::<Primitive>(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            undefined(FunctionCallbackInfo::<Value>::get_isolate(info)),
        );
    }

    #[inline]
    pub unsafe fn supports_fp_params(info: *const FunctionCallbackInfo<Value>) {
        let self_ = Self::unwrap_object(FunctionCallbackInfo::<Value>::this_(info));
        check_self_or_throw_slow!(self_, info);
        ReturnValue::<Value>::set_bool(
            &mut FunctionCallbackInfo::<Value>::get_return_value(info),
            (*self_).supports_fp_params,
        );
    }

    #[inline]
    pub unsafe fn fast_call_count(self) -> i32 { self.fast_call_count }

    #[inline]
    pub unsafe fn slow_call_count(self) -> i32 { self.slow_call_count }

    #[inline]
    pub unsafe fn reset_counts(this: *mut Self) {
        (*this).fast_call_count = 0;
        (*this).slow_call_count = 0;
    }

    pub const V8_WRAPPER_OBJECT_INDEX: i32 = 1;

    #[inline]
    pub unsafe fn is_valid_api_object(object: Local<Object>) -> bool {
        if Value::is_int32(Local::<Object>::arrow(&raw const object) as *const Value) {
            return false;
        }
        let instance_type = Internals::get_instance_type(ValueHelper::value_as_address::<Object>(
            Local::<Object>::deref(&raw const object),
        ));
        is_in_range(
            instance_type,
            crate::instance_types::api::kFirstJSApiObjectType,
            crate::instance_types::api::kLastJSApiObjectType,
        ) || instance_type == crate::instance_types::api::kJSSpecialApiObjectType
    }

    #[inline]
    pub unsafe fn unwrap_object(object: Local<Object>) -> *mut Self {
        if !Self::is_valid_api_object(object) {
            return std::ptr::null_mut::<Self>();
        }
        if Object::internal_field_count(Local::<Object>::arrow(&raw const object)) <= Self::V8_WRAPPER_OBJECT_INDEX {
            return std::ptr::null_mut::<Self>();
        }
        let wrapped = Object::get_aligned_pointer_from_internal_field(
            Local::<Object>::arrow(&raw const object),
            Self::V8_WRAPPER_OBJECT_INDEX,
            FAST_C_API_TAG,
        ) as *mut Self;
        check_not_null!(wrapped, c"(wrapped) != nullptr");
        wrapped
    }
}

rt::forward!(FastCApiObject as ClampCompareCompute<i32>: clamp_compare_compute(in_range: bool, real_arg: f64, checked_arg: i32) -> f64 = Self::clamp_compare_compute_i32);
rt::forward!(FastCApiObject as ClampCompareCompute<isize>: clamp_compare_compute(in_range: bool, real_arg: f64, checked_arg: isize) -> f64 = Self::clamp_compare_compute_isize);
rt::forward!(FastCApiObject as ClampCompareCompute<u32>: clamp_compare_compute(in_range: bool, real_arg: f64, checked_arg: u32) -> f64 = Self::clamp_compare_compute_u32);
rt::forward!(FastCApiObject as ClampCompareCompute<usize>: clamp_compare_compute(in_range: bool, real_arg: f64, checked_arg: usize) -> f64 = Self::clamp_compare_compute_usize);

pub trait ClampCompareCompute<IntegerT>: Sized {
    unsafe fn clamp_compare_compute(in_range: bool, real_arg: f64, checked_arg: IntegerT) -> f64;
}

/// The object is statically initialized for simplicity, typically the embedder
/// will take care of managing their C++ objects lifetime.
rt::thread_local! { pub static FAST_C_API_OBJECT: FastCApiObject = FastCApiObject { fast_call_count: 0, slow_call_count: 0, attribute_value: 0, supports_fp_params: true }; }

impl FastCApiObject {
    pub unsafe fn instance() -> *mut Self { FAST_C_API_OBJECT.p() }
}

pub unsafe fn create_fast_capi_object(info: *const FunctionCallbackInfo<Value>) {
    if !FunctionCallbackInfo::<Value>::is_construct_call(info) {
        Isolate::throw_error::<46, 46>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"FastCAPI helper must be constructed with new.\0"),
        );
        return;
    }
    let api_object = FunctionCallbackInfo::<Value>::this_(info);
    Object::set_aligned_pointer_in_internal_field(
        Local::<Object>::arrow(&raw const api_object),
        FastCApiObject::V8_WRAPPER_OBJECT_INDEX,
        FAST_C_API_OBJECT.p() as *mut rt::c_void,
        FAST_C_API_TAG,
    );
    Object::set_accessor_property(
        Local::<Object>::arrow(&raw const api_object),
        Local::<Name>::from_local(String::new_from_utf8_literal_with_type::<19, 19>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"supports_fp_params\0"),
            NewStringType::Normal,
        )),
        MaybeLocal::<Function>::to_local_checked(&mut FunctionTemplate::get_function(
            Local::<FunctionTemplate>::arrow(&FunctionTemplate::make(
                FunctionCallbackInfo::<Value>::get_isolate(info),
                Some(FastCApiObject::supports_fp_params),
                Local::<Data>::new(),
                Local::<Signature>::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            MaybeLocal::<Context>::to_local_checked(&mut Object::get_creation_context_with_isolate(
                Local::<Object>::arrow(&raw const api_object),
                FunctionCallbackInfo::<Value>::get_isolate(info),
            )),
        )),
        Local::<Function>::new(),
        NONE,
    );
}

impl Shell {
    pub unsafe fn create_test_fast_c_api_template(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        let api_obj_ctor = FunctionTemplate::make(
            isolate,
            Some(create_fast_capi_object),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        PerIsolateData::set_test_api_object_ctor(PerIsolateData::get(isolate), api_obj_ctor);
        let signature = Signature::make(isolate, api_obj_ctor);
        if THROW_NO_FALLBACK_FUNC_GUARD.begin() {
            *THROW_NO_FALLBACK_FUNC.p() = CFunction::make::<unsafe fn(usize) -> i32, CFunctionBuilderWithFunctionObject>(
                Some(FastCApiObject::throw_no_fallback_fast_callback_plain),
                Int64Representation::Number,
            );
            THROW_NO_FALLBACK_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"throw_no_fallback".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::throw_fallback_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                THROW_NO_FALLBACK_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if COPY_STR_FUNC_GUARD.begin() {
            *COPY_STR_FUNC.p() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions),
                    CFunctionBuilderWithFunctionObjectCTypeInfoBuilder,
                >(Some(FastCApiObject::copy_string_fast_callback_plain), Int64Representation::Number);
            COPY_STR_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"copy_string".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::copy_string_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                COPY_STR_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_C_FUNC_GUARD.begin() {
            *ADD_ALL_C_FUNC.p() = CFunction::make_5::<u32, isize, usize, f32, f64, f64>(
                Some(FastCApiObject::add_all_fast_callback_plain),
                Int64Representation::Number,
            );
            ADD_ALL_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if FAST_SETTER_GUARD.begin() {
            *FAST_SETTER.p() = CFunction::make::<
                unsafe fn(usize, i32, *mut FastApiCallbackOptions),
                CFunctionBuilderWithFunctionFastApiCallbackOptionsI32Void,
            >(
                Some(FastCApiObject::attribute_setter_fast_callback_plain),
                Int64Representation::Number,
            );
            FAST_SETTER_GUARD.end();
        }
        if FAST_GETTER_GUARD.begin() {
            *FAST_GETTER.p() = CFunction::make::<
                unsafe fn(usize, *mut FastApiCallbackOptions) -> i32,
                CFunctionBuilderWithFunctionI32FastApiCallbackOptions,
            >(
                Some(FastCApiObject::attribute_getter_fast_callback_plain),
                Int64Representation::Number,
            );
            FAST_GETTER_GUARD.end();
        }
        Template::set_accessor_property(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            Local::<Name>::from_local(MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
                isolate,
                c"fast_attribute".as_ptr(),
                NewStringType::Normal,
                -1,
            ))),
            FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::attribute_getter_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                FAST_GETTER.p(),
                0,
                0,
                0,
            ),
            FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::attribute_setter_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                FAST_SETTER.p(),
                0,
                0,
                0,
            ),
            NONE,
        );
        if ADD_ALL_SEQ_C_FUNC_GUARD.begin() {
            *ADD_ALL_SEQ_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Object>,
                false,
            >(
                Some(FastCApiObject::add_all_sequence_fast_callback_plain),
                Int64Representation::Number,
            );
            ADD_ALL_SEQ_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_sequence".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_sequence_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_SEQ_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC_GUARD.begin() {
            *ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Value>,
                false,
            >(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_u8),
                Int64Representation::Number,
            );
            ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_uint8_typed_array".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_INT32_TYPED_ARRAY_C_FUNC_GUARD.begin() {
            *ADD_ALL_INT32_TYPED_ARRAY_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Value>,
                false,
            >(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_i32),
                Int64Representation::Number,
            );
            ADD_ALL_INT32_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_int32_typed_array".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_INT32_TYPED_ARRAY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_INT64_TYPED_ARRAY_C_FUNC_GUARD.begin() {
            *ADD_ALL_INT64_TYPED_ARRAY_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Value>,
                false,
            >(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_isize),
                Int64Representation::Number,
            );
            ADD_ALL_INT64_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_int64_typed_array".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_INT64_TYPED_ARRAY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC_GUARD.begin() {
            *ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Value>,
                false,
            >(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_usize),
                Int64Representation::Number,
            );
            ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_uint64_typed_array".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC_GUARD.begin() {
            *ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Value>,
                false,
            >(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_u32),
                Int64Representation::Number,
            );
            ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_uint32_typed_array".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC_GUARD.begin() {
            *ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Value>,
                false,
            >(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_f32),
                Int64Representation::Number,
            );
            ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_float32_typed_array".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_NO_OPTIONS_C_FUNC_GUARD.begin() {
            *ADD_ALL_NO_OPTIONS_C_FUNC.p() = CFunction::make_4::<u32, isize, usize, f32, f64, f64>(
                Some(FastCApiObject::add_all_fast_callback_no_options_plain),
                Int64Representation::BigInt,
            );
            ADD_ALL_NO_OPTIONS_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_no_options".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_NO_OPTIONS_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC_GUARD.begin() {
            *ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC.p() = CFunction::make_2::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> f64,
                f64,
                Local<Value>,
                false,
            >(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_f64),
                Int64Representation::Number,
            );
            ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_float64_typed_array".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_OVERLOADS_GUARD.begin() {
            *ADD_ALL_OVERLOADS.start() = [*ADD_ALL_SEQ_C_FUNC.p(), *ADD_ALL_NO_OPTIONS_C_FUNC.p()];
            ADD_ALL_OVERLOADS_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_overload".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::new_with_c_function_overloads(
                isolate,
                Some(FastCApiObject::add_all_sequence_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                &span::<CFunction, *const CFunction>::with_first(ADD_ALL_OVERLOADS.p() as *const CFunction, 2),
            )),
            NONE,
        );
        if ADD_ALL_32BIT_INT_8ARGS_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_8ARGS_C_FUNC.p() = CFunction::make_7(
                Some(FastCApiObject::add_all32_bit_int_fast_callback_8_args_plain),
                Int64Representation::Number,
            );
            ADD_ALL_32BIT_INT_8ARGS_C_FUNC_GUARD.end();
        }
        if ADD_ALL_32BIT_INT_6ARGS_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_6ARGS_C_FUNC.p() = CFunction::make_5::<i32, i32, u32, u32, u32, i32>(
                Some(FastCApiObject::add_all32_bit_int_fast_callback_6_args_plain),
                Int64Representation::Number,
            );
            ADD_ALL_32BIT_INT_6ARGS_C_FUNC_GUARD.end();
        }
        if ADD_ALL_32BIT_INT_5ARGS_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_5ARGS_C_FUNC.p() =
                CFunction::make_4::<i32, i32, u32, u32, *mut FastApiCallbackOptions, i32>(
                    Some(FastCApiObject::add_all32_bit_int_fast_callback_5_args_plain),
                    Int64Representation::Number,
                );
            ADD_ALL_32BIT_INT_5ARGS_C_FUNC_GUARD.end();
        }
        if C_FUNCTION_OVERLOADS_GUARD.begin() {
            *C_FUNCTION_OVERLOADS.start() = [*ADD_ALL_32BIT_INT_6ARGS_C_FUNC.p(), *ADD_ALL_32BIT_INT_5ARGS_C_FUNC.p()];
            C_FUNCTION_OVERLOADS_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"overloaded_add_all_32bit_int".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::new_with_c_function_overloads(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                &span::<CFunction, *const CFunction>::with_first(C_FUNCTION_OVERLOADS.p() as *const CFunction, 2),
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"overloaded_add_all_8args".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_32BIT_INT_8ARGS_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"overloaded_add_all_32bit_int_no_sig".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::new_with_c_function_overloads(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                &span::<CFunction, *const CFunction>::with_first(C_FUNCTION_OVERLOADS.p() as *const CFunction, 2),
            )),
            NONE,
        );
        if ADD_32BIT_INT_C_FUNC_GUARD.begin() {
            *ADD_32BIT_INT_C_FUNC.p() =
                CFunction::make::<
                    unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32,
                    CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsI32,
                >(Some(FastCApiObject::add32_bit_int_fast_callback_plain), Int64Representation::Number);
            ADD_32BIT_INT_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_32bit_int".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add32_bit_int_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_32BIT_INT_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if ADD_ALL_ANNOTATE_C_FUNC_GUARD.begin() {
            *ADD_ALL_ANNOTATE_C_FUNC.p() = CFunction::make_6(
                Some(FastCApiObject::add_all_annotate_fast_callback_plain),
                Int64Representation::Number,
            );
            ADD_ALL_ANNOTATE_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_annotate_enforce_range".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_annotate_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ADD_ALL_ANNOTATE_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // Testing enforce range annotation.

        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if ENFORCE_RANGE_COMPARE_I32_C_FUNC_GUARD.begin() {
            *ENFORCE_RANGE_COMPARE_I32_C_FUNC.p() = CFunctionBuilderWithFunctionI32CTypeInfoBuilderNone::build_f64(
                &mut CFunctionBuilderWithFunctionI32CTypeInfoBuilderFastApiCallbackOptions::arg(
                    &mut CFunctionBuilder::fn_f64::<i32>(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::enforce_range_compare_plain_i32),
                    ),
                ),
            );
            ENFORCE_RANGE_COMPARE_I32_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_i32".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_i32),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ENFORCE_RANGE_COMPARE_I32_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if ENFORCE_RANGE_COMPARE_U32_C_FUNC_GUARD.begin() {
            *ENFORCE_RANGE_COMPARE_U32_C_FUNC.p() = CFunctionBuilderWithFunctionU32CTypeInfoBuilderNone::build_f64(
                &mut CFunctionBuilderWithFunctionU32CTypeInfoBuilderFastApiCallbackOptionsBool::arg(
                    &mut CFunctionBuilder::fn_f64::<u32>(
                        &mut CFunctionBuilder::new(),
                        Some(FastCApiObject::enforce_range_compare_plain_u32),
                    ),
                ),
            );
            ENFORCE_RANGE_COMPARE_U32_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_u32".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_u32),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ENFORCE_RANGE_COMPARE_U32_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if ENFORCE_RANGE_COMPARE_I64_C_FUNC_GUARD.begin() {
            *ENFORCE_RANGE_COMPARE_I64_C_FUNC.p() =
                CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolNone::build_f64(
                    &mut CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderBoolFastApiCallbackOptions::arg(
                        &mut CFunctionBuilder::fn_f64::<isize>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::enforce_range_compare_plain_isize),
                        ),
                    ),
                );
            ENFORCE_RANGE_COMPARE_I64_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_i64".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_isize),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ENFORCE_RANGE_COMPARE_I64_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if ENFORCE_RANGE_COMPARE_U64_C_FUNC_GUARD.begin() {
            *ENFORCE_RANGE_COMPARE_U64_C_FUNC.p() =
                CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolNone::build_f64(
                    &mut CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderBoolFastApiCallbackOptions::arg(
                        &mut CFunctionBuilder::fn_f64::<usize>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::enforce_range_compare_plain_usize),
                        ),
                    ),
                );
            ENFORCE_RANGE_COMPARE_U64_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"enforce_range_compare_u64".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_usize),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                ENFORCE_RANGE_COMPARE_U64_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // Testing clamp annotation.

        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if CLAMP_COMPARE_I32_C_FUNC_GUARD.begin() {
            *CLAMP_COMPARE_I32_C_FUNC.p() =
                CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<
                    CTypeInfoBuilderNone<i32, { CTypeInfoFlags::ClampBit as u8 }>,
                >::build(
                    &mut CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<CTypeInfoBuilder<i32>>::arg(
                        &mut CFunctionBuilder::fn_bool::<i32>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::clamp_compare_plain_i32),
                        ),
                    ),
                );
            CLAMP_COMPARE_I32_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_i32".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_i32),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                CLAMP_COMPARE_I32_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if CLAMP_COMPARE_U32_C_FUNC_GUARD.begin() {
            *CLAMP_COMPARE_U32_C_FUNC.p() =
                CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<
                    CTypeInfoBuilderNone<u32, { CTypeInfoFlags::ClampBit as u8 }>,
                >::build(
                    &mut CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<CTypeInfoBuilder<u32>>::arg(
                        &mut CFunctionBuilder::fn_bool::<u32>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::clamp_compare_plain_u32),
                        ),
                    ),
                );
            CLAMP_COMPARE_U32_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_u32".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_u32),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                CLAMP_COMPARE_U32_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if CLAMP_COMPARE_I64_C_FUNC_GUARD.begin() {
            *CLAMP_COMPARE_I64_C_FUNC.p() =
                CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<
                    CTypeInfoBuilderNone<isize, { CTypeInfoFlags::ClampBit as u8 }>,
                >::build(
                    &mut CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<CTypeInfoBuilder<isize>>::arg(
                        &mut CFunctionBuilder::fn_bool::<isize>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::clamp_compare_plain_isize),
                        ),
                    ),
                );
            CLAMP_COMPARE_I64_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_i64".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_isize),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                CLAMP_COMPARE_I64_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if CLAMP_COMPARE_U64_C_FUNC_GUARD.begin() {
            *CLAMP_COMPARE_U64_C_FUNC.p() =
                CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<
                    CTypeInfoBuilderNone<usize, { CTypeInfoFlags::ClampBit as u8 }>,
                >::build(
                    &mut CFunctionBuilderWithFunctionF64CTypeInfoBuilder::<CTypeInfoBuilder<usize>>::arg(
                        &mut CFunctionBuilder::fn_bool::<usize>(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::clamp_compare_plain_usize),
                        ),
                    ),
                );
            CLAMP_COMPARE_U64_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"clamp_compare_u64".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_usize),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                CLAMP_COMPARE_U64_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // Testing restricted float annotation.

        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if CHECK_RESTRICTED_FLOAT32_C_FUNC_GUARD.begin() {
            *CHECK_RESTRICTED_FLOAT32_C_FUNC.p() =
                CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void::build_f32_number(
                    &mut CFunctionBuilderWithFunctionFastApiCallbackOptionsF32Void_2::arg(
                        &mut CFunctionBuilder::fn_fast_api_callback_options::<
                            unsafe fn(usize, f32, *mut FastApiCallbackOptions),
                            (),
                            f32,
                            false,
                        >(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::check_restricted_float32_fast_callback_plain),
                        ),
                    ),
                );
            CHECK_RESTRICTED_FLOAT32_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"check_restricted_float32".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::check_restricted_float32_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                CHECK_RESTRICTED_FLOAT32_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if CHECK_RESTRICTED_FLOAT64_C_FUNC_GUARD.begin() {
            *CHECK_RESTRICTED_FLOAT64_C_FUNC.p() =
                CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void::build_f64_number(
                    &mut CFunctionBuilderWithFunctionFastApiCallbackOptionsF64Void_2::arg(
                        &mut CFunctionBuilder::fn_fast_api_callback_options::<
                            unsafe fn(usize, f64, *mut FastApiCallbackOptions),
                            (),
                            f64,
                            false,
                        >(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::check_restricted_float64_fast_callback_plain),
                        ),
                    ),
                );
            CHECK_RESTRICTED_FLOAT64_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"check_restricted_float64".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::check_restricted_float64_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                CHECK_RESTRICTED_FLOAT64_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if IS_VALID_API_OBJECT_C_FUNC_GUARD.begin() {
            *IS_VALID_API_OBJECT_C_FUNC.p() = CFunction::make::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool,
                CFunctionBuilderWithFunctionFastApiCallbackOptionsValueBool,
            >(
                Some(FastCApiObject::is_fast_c_api_object_fast_callback_plain),
                Int64Representation::Number,
            );
            IS_VALID_API_OBJECT_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"is_fast_c_api_object".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::is_fast_c_api_object_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                IS_VALID_API_OBJECT_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if CALL_TO_NUMBER_C_FUNC_GUARD.begin() {
            *CALL_TO_NUMBER_C_FUNC.p() =
                CFunction::make::<
                    unsafe fn(usize, usize, *mut FastApiCallbackOptions),
                    CFunctionBuilderWithFunctionFastApiCallbackOptionsObjectVoid,
                >(Some(FastCApiObject::call_to_number_fast_callback_plain), Int64Representation::Number);
            CALL_TO_NUMBER_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"call_to_number".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::call_to_number_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                CALL_TO_NUMBER_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if TEST_WASM_MEMORY_C_FUNC_GUARD.begin() {
            *TEST_WASM_MEMORY_C_FUNC.p() = CFunction::make::<
                unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool,
                CFunctionBuilderWithFunctionFastApiCallbackOptionsU32Bool,
            >(
                Some(FastCApiObject::test_wasm_memory_fast_callback_plain),
                Int64Representation::Number,
            );
            TEST_WASM_MEMORY_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"test_wasm_memory".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::test_wasm_memory_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                Local::<Signature>::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                TEST_WASM_MEMORY_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"assert_is_external".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::assert_is_external),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if GET_POINTER_C_FUNC_GUARD.begin() {
            *GET_POINTER_C_FUNC.p() =
                CFunction::make::<
                    unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                    CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions,
                >(Some(FastCApiObject::get_pointer_fast_callback_plain), Int64Representation::Number);
            GET_POINTER_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"get_pointer".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::get_pointer_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                GET_POINTER_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if GET_NULL_POINTER_C_FUNC_GUARD.begin() {
            *GET_NULL_POINTER_C_FUNC.p() = CFunction::make::<
                unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                CFunctionBuilderWithFunctionVoidPtrFastApiCallbackOptions,
            >(
                Some(FastCApiObject::get_null_pointer_fast_callback_plain),
                Int64Representation::Number,
            );
            GET_NULL_POINTER_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"get_null_pointer".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::get_null_pointer_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                GET_NULL_POINTER_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if PASS_POINTER_C_FUNC_GUARD.begin() {
            *PASS_POINTER_C_FUNC.p() =
                CFunction::make::<
                    unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                    CFunctionBuilderWithFunctionFastApiCallbackOptionsVoid,
                >(Some(FastCApiObject::pass_pointer_fast_callback_plain), Int64Representation::Number);
            PASS_POINTER_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"pass_pointer".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::pass_pointer_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                PASS_POINTER_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if COMPARE_POINTERS_C_FUNC_GUARD.begin() {
            *COMPARE_POINTERS_C_FUNC.p() = CFunction::make::<
                unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool,
                CFunctionBuilderWithFunctionVoidCTypeInfoBuilder,
            >(
                Some(FastCApiObject::compare_pointers_fast_callback_plain),
                Int64Representation::Number,
            );
            COMPARE_POINTERS_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"compare_pointers".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::compare_pointers_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                COMPARE_POINTERS_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if SUM_INT64_AS_NUMBER_C_FUNC_GUARD.begin() {
            *SUM_INT64_AS_NUMBER_C_FUNC.p() =
                CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize::build_isize_number(
                    &mut CFunctionBuilder::fn_::<
                        unsafe fn(usize, isize, isize, *mut FastApiCallbackOptions) -> isize,
                        CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sum_int64_fast_callback_plain)
                    ),
                );
            SUM_INT64_AS_NUMBER_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_int64_as_number".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_int64_as_number_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                SUM_INT64_AS_NUMBER_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if SUM_INT64_AS_BIGINT_C_FUNC_GUARD.begin() {
            *SUM_INT64_AS_BIGINT_C_FUNC.p() =
                CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize::build_isize_bigint(
                    &mut CFunctionBuilder::fn_::<
                        unsafe fn(usize, isize, isize, *mut FastApiCallbackOptions) -> isize,
                        CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sum_int64_fast_callback_plain)
                    ),
                );
            SUM_INT64_AS_BIGINT_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_int64_as_bigint".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_int64_as_bigint_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                SUM_INT64_AS_BIGINT_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if SUM_UINT64_AS_NUMBER_C_FUNC_GUARD.begin() {
            *SUM_UINT64_AS_NUMBER_C_FUNC.p() =
                CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize::build_usize_number(
                    &mut CFunctionBuilder::fn_::<
                        unsafe fn(usize, usize, usize, *mut FastApiCallbackOptions) -> usize,
                        CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sum_uint64_fast_callback_plain)
                    ),
                );
            SUM_UINT64_AS_NUMBER_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_uint64_as_number".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_uint64_as_number_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                SUM_UINT64_AS_NUMBER_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if SUM_UINT64_AS_BIGINT_C_FUNC_GUARD.begin() {
            *SUM_UINT64_AS_BIGINT_C_FUNC.p() =
                CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize::build_usize_bigint(
                    &mut CFunctionBuilder::fn_::<
                        unsafe fn(usize, usize, usize, *mut FastApiCallbackOptions) -> usize,
                        CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize,
                    >(
                        &mut CFunctionBuilder::new(), Some(FastCApiObject::sum_uint64_fast_callback_plain)
                    ),
                );
            SUM_UINT64_AS_BIGINT_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"sum_uint64_as_bigint".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_uint64_as_bigint_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                SUM_UINT64_AS_BIGINT_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"fast_call_count".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::fast_call_count_with_info),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"slow_call_count".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::slow_call_count_with_info),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"reset_counts".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::reset_counts_with_info),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                std::ptr::null::<CFunction>(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC.p() =
                CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectNone::build_none(
                    &mut CFunctionBuilderWithFunctionI32CTypeInfoBuilderObjectFastApiCallbackOptions::arg::<
                        CTypeInfoBuilderNone<u32, { CTypeInfoFlags::EnforceRangeBit as u8 }>,
                    >(&mut CFunctionBuilderWithFunctionI32CTypeInfoBuilderObject::arg::<
                        CTypeInfoBuilder<u32>,
                    >(
                        &mut CFunctionBuilder::fn_i32_fast_api_callback_options(
                            &mut CFunctionBuilder::new(),
                            Some(FastCApiObject::add_all32_bit_int_fast_callback_5_args_plain),
                        ),
                    )),
                );
            ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC_GUARD.end();
        }
        Template::set_isolate(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::prototype_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))) as *mut Template,
            isolate,
            c"add_all_5args_enforce_range".as_ptr(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback),
                Local::<Data>::from_local_value(Local::<Value>::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
                ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC.p(),
                0,
                0,
                0,
            )),
            NONE,
        );
        ObjectTemplate::set_internal_field_count(
            Local::<ObjectTemplate>::arrow(&FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(
                &raw const api_obj_ctor,
            ))),
            FastCApiObject::V8_WRAPPER_OBJECT_INDEX + 1,
        );
        api_obj_ctor
    }
}

pub static THROW_NO_FALLBACK_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static THROW_NO_FALLBACK_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static COPY_STR_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static COPY_STR_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static FAST_SETTER: rt::Global<CFunction> = rt::Global::zeroed();

pub static FAST_SETTER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static FAST_GETTER: rt::Global<CFunction> = rt::Global::zeroed();

pub static FAST_GETTER_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_SEQ_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_SEQ_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_INT32_TYPED_ARRAY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_INT32_TYPED_ARRAY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_INT64_TYPED_ARRAY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_INT64_TYPED_ARRAY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_NO_OPTIONS_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_NO_OPTIONS_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_OVERLOADS: rt::Late<[CFunction; 2]> = rt::Late::zeroed();

pub static ADD_ALL_OVERLOADS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_32BIT_INT_8ARGS_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_32BIT_INT_8ARGS_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_32BIT_INT_6ARGS_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_32BIT_INT_6ARGS_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_32BIT_INT_5ARGS_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_32BIT_INT_5ARGS_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static C_FUNCTION_OVERLOADS: rt::Late<[CFunction; 2]> = rt::Late::zeroed();

pub static C_FUNCTION_OVERLOADS_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_32BIT_INT_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_32BIT_INT_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_ANNOTATE_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_ANNOTATE_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

// Testing enforce range annotation.

pub static ENFORCE_RANGE_COMPARE_I32_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ENFORCE_RANGE_COMPARE_I32_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ENFORCE_RANGE_COMPARE_U32_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ENFORCE_RANGE_COMPARE_U32_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ENFORCE_RANGE_COMPARE_I64_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ENFORCE_RANGE_COMPARE_I64_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ENFORCE_RANGE_COMPARE_U64_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ENFORCE_RANGE_COMPARE_U64_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

// Testing clamp annotation.

pub static CLAMP_COMPARE_I32_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static CLAMP_COMPARE_I32_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static CLAMP_COMPARE_U32_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static CLAMP_COMPARE_U32_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static CLAMP_COMPARE_I64_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static CLAMP_COMPARE_I64_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static CLAMP_COMPARE_U64_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static CLAMP_COMPARE_U64_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

// Testing restricted float annotation.

pub static CHECK_RESTRICTED_FLOAT32_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static CHECK_RESTRICTED_FLOAT32_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static CHECK_RESTRICTED_FLOAT64_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static CHECK_RESTRICTED_FLOAT64_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static IS_VALID_API_OBJECT_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static IS_VALID_API_OBJECT_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static CALL_TO_NUMBER_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static CALL_TO_NUMBER_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static TEST_WASM_MEMORY_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static TEST_WASM_MEMORY_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static GET_POINTER_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static GET_POINTER_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static GET_NULL_POINTER_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static GET_NULL_POINTER_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static PASS_POINTER_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static PASS_POINTER_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static COMPARE_POINTERS_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static COMPARE_POINTERS_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static SUM_INT64_AS_NUMBER_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static SUM_INT64_AS_NUMBER_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static SUM_INT64_AS_BIGINT_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static SUM_INT64_AS_BIGINT_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static SUM_UINT64_AS_NUMBER_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static SUM_UINT64_AS_NUMBER_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static SUM_UINT64_AS_BIGINT_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static SUM_UINT64_AS_BIGINT_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub static ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC: rt::Global<CFunction> = rt::Global::zeroed();

pub static ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC_GUARD: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn create_leaf_interface_object(info: *const FunctionCallbackInfo<Value>) {
    if !FunctionCallbackInfo::<Value>::is_construct_call(info) {
        Isolate::throw_error::<55, 55>(
            FunctionCallbackInfo::<Value>::get_isolate(info),
            rt::literal(b"LeafInterfaceType helper must be constructed with new.\0"),
        );
    }
}

impl Shell {
    pub unsafe fn create_leaf_interface_type_template(isolate: *mut Isolate) -> Local<FunctionTemplate> {
        let leaf_object_ctor = FunctionTemplate::make(
            isolate,
            Some(create_leaf_interface_object),
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        FunctionTemplate::set_class_name(
            Local::<FunctionTemplate>::arrow(&raw const leaf_object_ctor),
            String::new_from_utf8_literal_with_type::<18, 18>(
                isolate,
                rt::literal(b"LeafInterfaceType\0"),
                NewStringType::Normal,
            ),
        );
        leaf_object_ctor
    }
}

pub unsafe fn d8_intercept_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    d8_intercept_callback(rt::same_bytes(p0), p1) as u32
}

pub unsafe fn d8_intercept_callback(property: Local<Name>, info: *const PropertyCallbackInfo<Value>) -> Intercepted {
    let isolate = PropertyCallbackInfo::<Value>::get_isolate(info);
    let data = PropertyCallbackInfo::<Value>::data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>(info)
        .as_value();
    if !Value::is_function(Local::<Value>::arrow(&raw const data)) {
        Isolate::throw_error::<40, 40>(isolate, rt::literal(b"Interceptor callback must be a function\0"));
        return Intercepted::Yes;
    }
    let context = Isolate::get_current_context(isolate);
    let fn_ = data.as_function();
    let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_name(property)];
    let mut ret_ = Local::<Value>::new();
    if MaybeLocal::<Value>::to_local(
        &Function::call(
            Local::<Function>::arrow(&raw const fn_),
            context,
            Local::<Value>::from_local_object(PropertyCallbackInfo::<Value>::holder(info)),
            1,
            &raw mut argv as *mut Local<Value>,
        ),
        &raw mut ret_,
    ) {
        ReturnValue::<Value>::set_local::<Value>(&mut PropertyCallbackInfo::<Value>::get_return_value(info), ret_);
    }
    // TODO(leszeks): Add a mechanism to allow not intercepting.
    Intercepted::Yes
}

#[repr(u64)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessPolicy {
    Deny = 0,
    Allow = 1,
    SameContext = 2,
    SecurityToken = 3,
}

impl AccessPolicy {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: usize) -> Self {
        if number > Self::SecurityToken as usize {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub unsafe fn parse_access_policy(isolate: *mut Isolate, val: Local<Value>, policy: *mut AccessPolicy) -> bool {
    if Value::is_boolean(Local::<Value>::arrow(&raw const val)) {
        *policy = if Value::boolean_value(Local::<Value>::arrow(&raw const val), isolate) {
            AccessPolicy::Allow
        } else {
            AccessPolicy::Deny
        };
        return true;
    }
    if Value::is_string(Local::<Value>::arrow(&raw const val)) {
        rt::object!(str_ = Utf8Value::construct(isolate, val));
        if strcmp(Utf8Value::deref_mut(str_), c"same-context".as_ptr()) == 0 {
            *policy = AccessPolicy::SameContext;
            return true;
        }
        if strcmp(Utf8Value::deref_mut(str_), c"security-token".as_ptr()) == 0 {
            *policy = AccessPolicy::SecurityToken;
            return true;
        }
    }
    Isolate::throw_error::<81, 81>(
        isolate,
        rt::literal(b"Invalid access policy: expected true, false, \"same-context\", or \"security-token\"\0"),
    );
    false
}

pub unsafe fn d8_access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    if Object::internal_field_count(Local::<Object>::arrow(&raw const accessed_object)) == 0 {
        return true;
    }
    let policy = AccessPolicy::from_raw(Object::get_aligned_pointer_from_internal_field(
        Local::<Object>::arrow(&raw const accessed_object),
        0,
        EMBEDDER_DATA_TYPE_TAG_DEFAULT,
    ) as usize);
    match policy {
        AccessPolicy::Allow => true,
        AccessPolicy::Deny => false,
        AccessPolicy::SameContext => {
            let isolate = Isolate::get_current();
            let mut creation_context = Local::<Context>::new();
            if MaybeLocal::<Context>::to_local(
                &Object::get_creation_context_with_isolate(Local::<Object>::arrow(&raw const accessed_object), isolate),
                &raw mut creation_context,
            ) {
                return Local::<Context>::eq::<Context>(&raw const accessing_context, &raw const creation_context);
            }
            false
        }
        AccessPolicy::SecurityToken => {
            let isolate = Isolate::get_current();
            let mut creation_context = Local::<Context>::new();
            if MaybeLocal::<Context>::to_local(
                &Object::get_creation_context_with_isolate(Local::<Object>::arrow(&raw const accessed_object), isolate),
                &raw mut creation_context,
            ) {
                return Value::strict_equals(
                    Local::<Value>::arrow(&Context::get_security_token(Local::<Context>::arrow(
                        &raw const accessing_context,
                    ))),
                    Context::get_security_token(Local::<Context>::arrow(&raw const creation_context)),
                );
            }
            false
        }
    }
}

pub unsafe fn d8_access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    d8_access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

impl Shell {
    pub unsafe fn create_interceptor_object(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) == 0
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<49, 49>(isolate, rt::literal(b"Usage: d8.test.createInterceptorObject(function)\0"));
            return;
        }
        let context = Isolate::get_current_context(isolate);
        let ctor = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const ctor));
        ObjectTemplate::set_handler(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            &NamedPropertyHandlerConfiguration::new(
                Some(d8_intercept_callback_plain),
                None,
                None,
                None,
                None,
                Local::<Data>::from_local_value(FunctionCallbackInfo::<Value>::index(info, 0)),
                property_handler_flags::NONE,
            ),
        );
        let mut fn_ = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(
            &FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !MaybeLocal::<Object>::to_local(
            &Function::new_instance(Local::<Function>::arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), instance);
    }

    pub unsafe fn create_access_checked_object(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) == 0 {
            Isolate::throw_error::<49, 49>(isolate, rt::literal(b"Usage: d8.test.createAccessCheckedObject(policy)\0"));
            return;
        }
        let mut policy = AccessPolicy::Deny;
        if !parse_access_policy(isolate, FunctionCallbackInfo::<Value>::index(info, 0), &raw mut policy) {
            return;
        }
        let context = Isolate::get_current_context(isolate);
        let ctor = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const ctor));
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const templ), 1);
        ObjectTemplate::set_access_check_callback(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            Some(d8_access_check_plain),
            Local::<Value>::new(),
        );
        let mut fn_ = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(
            &FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !MaybeLocal::<Object>::to_local(
            &Function::new_instance(Local::<Function>::arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        Object::set_aligned_pointer_in_internal_field(
            Local::<Object>::arrow(&raw const instance),
            0,
            policy as usize as *mut rt::c_void,
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), instance);
    }

    pub unsafe fn create_access_checked_interceptor_object(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) < 2
            || !Value::is_function(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 1)))
        {
            Isolate::throw_error::<70, 70>(
                isolate,
                rt::literal(b"Usage: d8.test.createAccessCheckedInterceptorObject(policy, function)\0"),
            );
            return;
        }
        let mut policy = AccessPolicy::Deny;
        if !parse_access_policy(isolate, FunctionCallbackInfo::<Value>::index(info, 0), &raw mut policy) {
            return;
        }
        let context = Isolate::get_current_context(isolate);
        let ctor = FunctionTemplate::make(
            isolate,
            None,
            Local::<Data>::new(),
            Local::<Signature>::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            std::ptr::null::<CFunction>(),
            0,
            0,
            0,
        );
        let templ = FunctionTemplate::instance_template(Local::<FunctionTemplate>::arrow(&raw const ctor));
        ObjectTemplate::set_internal_field_count(Local::<ObjectTemplate>::arrow(&raw const templ), 1);
        ObjectTemplate::set_access_check_callback_and_handler(
            Local::<ObjectTemplate>::arrow(&raw const templ),
            Some(d8_access_check_plain),
            &NamedPropertyHandlerConfiguration::new(
                Some(d8_intercept_callback_plain),
                None,
                None,
                None,
                None,
                Local::<Data>::from_local_value(FunctionCallbackInfo::<Value>::index(info, 1)),
                property_handler_flags::NONE,
            ),
            &IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::<Data>::new(),
                property_handler_flags::NONE,
            ),
            Local::<Value>::new(),
        );
        let mut fn_ = Local::<Function>::new();
        if !MaybeLocal::<Function>::to_local(
            &FunctionTemplate::get_function(Local::<FunctionTemplate>::arrow(&raw const ctor), context),
            &raw mut fn_,
        ) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !MaybeLocal::<Object>::to_local(
            &Function::new_instance(Local::<Function>::arrow(&raw const fn_), context),
            &raw mut instance,
        ) {
            return;
        }
        Object::set_aligned_pointer_in_internal_field(
            Local::<Object>::arrow(&raw const instance),
            0,
            policy as usize as *mut rt::c_void,
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        ReturnValue::<Value>::set_local::<Object>(&mut FunctionCallbackInfo::<Value>::get_return_value(info), instance);
    }

    pub unsafe fn set_access_policy(info: *const FunctionCallbackInfo<Value>) {
        let isolate = FunctionCallbackInfo::<Value>::get_isolate(info);
        if FunctionCallbackInfo::<Value>::length(info) < 2
            || !Value::is_object(Local::<Value>::arrow(&FunctionCallbackInfo::<Value>::index(info, 0)))
        {
            Isolate::throw_error::<47, 47>(isolate, rt::literal(b"Usage: d8.test.setAccessPolicy(object, policy)\0"));
            return;
        }
        let obj = FunctionCallbackInfo::<Value>::index(info, 0).as_();
        if Object::internal_field_count(Local::<Object>::arrow(&raw const obj)) == 0 {
            Isolate::throw_error::<38, 38>(isolate, rt::literal(b"Object does not support access checks\0"));
            return;
        }
        let mut policy = AccessPolicy::Deny;
        if !parse_access_policy(isolate, FunctionCallbackInfo::<Value>::index(info, 1), &raw mut policy) {
            return;
        }
        Object::set_aligned_pointer_in_internal_field(
            Local::<Object>::arrow(&raw const obj),
            0,
            policy as usize as *mut rt::c_void,
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
    }
}
