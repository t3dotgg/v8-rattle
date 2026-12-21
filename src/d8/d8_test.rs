// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/d8/d8-test.cc

use crate::imports::strcmp;
use crate::include::v8_container::Array;
use crate::include::v8_context::{Context, ContextScope};
use crate::include::v8_data::Data;
use crate::include::v8_external::External;
use crate::include::v8_fast_api_calls::{
    CFunction, CFunctionBuilder, CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize,
    CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize, CTypeInfoBuilder, CTypeInfoBuilderNone,
    FAST_API_POINTER_TAG, FastApiCallbackOptions, FastOneByteString, Int64Representation, c_type_info_flags,
};
use crate::include::v8_function::Function;
use crate::include::v8_function_callback::{FunctionCallbackInfo, PropertyCallbackInfo};
use crate::include::v8_internal::{Internals, ValueHelper};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{HandleScope, Local};
use crate::include::v8_object::{EMBEDDER_DATA_TYPE_TAG_DEFAULT, NONE, Object, SideEffectType};
use crate::include::v8_primitive::{BigInt, Integer, Name, NewStringType, Number, String, Utf8Value, null, undefined};
use crate::include::v8_template::{
    ConstructorBehavior, FunctionTemplate, IndexedPropertyHandlerConfiguration, Intercepted,
    NamedPropertyHandlerConfiguration, Signature, property_handler_flags,
};
use crate::include::v8_value::Value;
use crate::lib::algorithm::clamp;
use crate::lib::math::{isfinite, isfinite_f64, isnan_f64};
use crate::lib::span::span;
use crate::src::api::api::try_to_copy_and_convert_array_to_cpp_buffer_f64;
use crate::src::base::bounds::is_in_range;
use crate::src::base::logging::{check, check_eq, check_eq_2, check_eq_4, check_gt, check_le, check_not_null, fatal};
use crate::src::base::macros::{Use, use_};
use crate::src::base::numerics::safe_conversions::{IS_SUPPORTED, IsValueInRangeFastOp, is_value_in_range_for_numeric_type};
use crate::src::base::numerics::safe_conversions_impl::{
    DstRangeRelationToSrcRangeImpl, DstRangeRelationToSrcRangeImplUnsigned,
};
use crate::src::common::globals::{MAX_SAFE_INTEGER, MIN_SAFE_INTEGER};
use crate::src::d8::d8::{PerIsolateData, Shell};
use crate::src::flags::flags::V8_FLAGS;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::api::api::validate_callback_info_value};

macro_rules! check_self_or_throw_fast_options {
    ($return_value:expr, $self:expr, $options:expr) => {
        if $self.is_null() {
            let _handle_scope = rt::scoped(crate::include::v8_local_handle::HandleScope::new($options.isolate));
            $options.isolate.throw_error::<64, 64>(Ptr::new(rt::literal(
                b"This method is not defined on objects inheriting from FastCAPI.\0",
            )));
            return $return_value;
        }
    };
}
pub(crate) use check_self_or_throw_fast_options;

macro_rules! check_self_or_throw_slow {
    ($self:expr, $info:expr) => {
        if $self.is_null() {
            $info.get_isolate().throw_error::<64, 64>(Ptr::new(rt::literal(
                b"This method is not defined on objects inheriting from FastCAPI.\0",
            )));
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
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let isolate = Isolate::get_current();
        let _scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        rt::object!(context_scope = ContextScope::construct(context));
        isolate.throw_error::<29, 29>(Ptr::new(rt::literal(b"Exception from fast callback\0")));
        0
    }

    pub unsafe fn throw_no_fallback_fast_callback_plain(p0: usize) -> i32 {
        Self::throw_no_fallback_fast_callback(rt::same_bytes(p0))
    }

    #[inline]
    pub unsafe fn throw_fallback_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        info.get_isolate().throw_error::<29, 29>(Ptr::new(rt::literal(b"Exception from slow callback\0")));
    }

    pub unsafe fn throw_fallback_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::throw_fallback_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn copy_string_fast_callback(
        receiver: Local<Object>,
        source: Ptr<FastOneByteString>,
        out: Local<Object>,
        options: Ptr<FastApiCallbackOptions>,
    ) {
        let self_ = Self::unwrap_object(receiver);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !out.is_uint8_array() {
            options.isolate.throw_error::<66, 66>(Ptr::new(rt::literal(
                b"Invalid parameter, the second parameter has to be a a Uint8Array.\0",
            )));
            return;
        }
        let array = out.as_uint8_array();
        if array.length() < source.length as usize {
            options
                .isolate
                .throw_error::<51, 51>(Ptr::new(rt::literal(b"Invalid parameter, destination array is too small.\0")));
            return;
        }
        let memory = array.get_buffer().data().cast::<u8>();
        rt::memcpy(memory.cast::<rt::c_void>(), source.data.cast::<rt::c_void>(), source.length as usize);
    }

    pub unsafe fn copy_string_fast_callback_plain(
        p0: usize,
        p1: *const FastOneByteString,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) {
        Self::copy_string_fast_callback(rt::same_bytes(p0), Ptr::new(p1), rt::same_bytes(p2), Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn copy_string_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
    }

    pub unsafe fn copy_string_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::copy_string_slow_callback(Ptr::new(p0))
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
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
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
        Self::add_all_fast_callback(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, Ptr::new(p7))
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
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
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
    pub unsafe fn add_all_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if info.length() > 0 && info.index(0).is_number() {
            sum += Ptr::to(&mut info.index(0).int32_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 1 && info.index(1).is_number() {
            sum += Ptr::to(&mut info.index(1).uint32_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 2 && info.index(2).is_number() {
            sum += Ptr::to(&mut info.index(2).integer_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 3 && info.index(3).is_number() {
            sum += Ptr::to(&mut info.index(3).integer_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 4 && info.index(4).is_number() {
            sum += Ptr::to(&mut info.index(4).number_value(isolate.get_current_context())).from_just_move();
        } else {
            sum += f64::NAN;
        }
        if info.length() > 5 && info.index(5).is_number() {
            sum += Ptr::to(&mut info.index(5).number_value(isolate.get_current_context())).from_just_move();
        } else {
            sum += f64::NAN;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, sum));
    }

    pub unsafe fn add_all_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::add_all_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn add_all_sequence_js_array_helper(isolate: Ptr<Isolate>, seq_arg: Local<Array>) -> f64 {
        if V8_FLAGS.fuzzing.to_value() {
            // TODO(418936518): The code below may trigger deopt. Once deopt support
            // for fast API calls with return values is supported, remove this early
            // return here again.
            return 0.0;
        }
        let mut sum: f64 = 0.0;
        let length = seq_arg.length();
        if length > 1024 {
            isolate.throw_error::<53, 53>(Ptr::new(rt::literal(
                b"Invalid length of array, must be between 0 and 1024.\0",
            )));
            return sum;
        }
        for i in 0..length {
            let maybe_element = seq_arg
                .get(isolate.get_current_context(), Local::from_local_integer(Integer::new_from_unsigned(isolate, i)));
            if maybe_element.is_empty() {
                return sum;
            }
            let element = maybe_element.to_local_checked();
            if element.is_number() {
                let value = Ptr::to(&mut element.to_number(isolate.get_current_context())).to_local_checked().value();
                sum += value;
            } else if element.is_undefined() {
                // Hole: ignore the element.
            } else {
                isolate.throw_error::<35, 35>(Ptr::new(rt::literal(b"unexpected element type in JSArray\0")));
                return sum;
            }
        }
        sum
    }

    #[inline]
    pub unsafe fn add_all_sequence_fast_callback(
        receiver: Local<Object>,
        seq_arg: Local<Object>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        if seq_arg.is_uint32_array() {
            return Self::add_all_typed_array_fast_callback_u32(receiver, Local::from_local_object(seq_arg), options);
        }
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !seq_arg.is_array() {
            options
                .isolate
                .throw_error::<50, 50>(Ptr::new(rt::literal(b"This method expects an array as a first argument.\0")));
            return 0.0;
        }
        let array = seq_arg.as_array_();
        let length = array.length();
        if length > 1024 {
            options.isolate.throw_error::<53, 53>(Ptr::new(rt::literal(
                b"Invalid length of array, must be between 0 and 1024.\0",
            )));
            return 0.0;
        }
        rt::local!(buffer, [f64; 1024]);
        let result = try_to_copy_and_convert_array_to_cpp_buffer_f64(array, buffer.cast(), 1024);
        if !result {
            return Self::add_all_sequence_js_array_helper(options.isolate, array);
        }
        // DCHECK_EQ(array->Length(), length);
        let mut sum: f64 = 0.0;
        for i in 0..length {
            sum += *buffer.cast::<f64>().offset(i as isize);
        }
        sum
    }

    pub unsafe fn add_all_sequence_fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) -> f64 {
        Self::add_all_sequence_fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_sequence_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 {
            self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
            isolate.throw_error::<42, 42>(Ptr::new(rt::literal(b"This method expects at least 1 arguments.\0")));
            return;
        }
        if info.index(0).is_typed_array() {
            Self::add_all_typed_array_slow_callback(info);
            return;
        }
        if info.index(0).is_number() {
            Self::add_all_slow_callback(info);
            return;
        }
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.index(0).is_undefined() {
            let dummy_result: f64 = 0.0;
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, dummy_result));
            return;
        }
        if !info.index(0).is_array() {
            isolate
                .throw_error::<50, 50>(Ptr::new(rt::literal(b"This method expects an array as a first argument.\0")));
            return;
        }
        let seq_arg = info.index(0).as_array_();
        let sum = Self::add_all_sequence_js_array_helper(isolate, seq_arg);
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, sum));
    }

    pub unsafe fn add_all_sequence_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::add_all_sequence_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_f64(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !typed_array_arg.is_typed_array() {
            options.isolate.throw_error::<54, 54>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a first argument.\0",
            )));
            return 0.0;
        }
        let memory = typed_array_arg.as_typed_array().get_buffer().data().cast::<f64>();
        let length = typed_array_arg.as_typed_array().byte_length() / size_of::<f64>();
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
        Self::add_all_typed_array_fast_callback_f64(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_f32(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !typed_array_arg.is_typed_array() {
            options.isolate.throw_error::<54, 54>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a first argument.\0",
            )));
            return 0.0;
        }
        let memory = typed_array_arg.as_typed_array().get_buffer().data().cast::<f32>();
        let length = typed_array_arg.as_typed_array().byte_length() / size_of::<f32>();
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
        Self::add_all_typed_array_fast_callback_f32(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_i32(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !typed_array_arg.is_typed_array() {
            options.isolate.throw_error::<54, 54>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a first argument.\0",
            )));
            return 0.0;
        }
        let memory = typed_array_arg.as_typed_array().get_buffer().data().cast::<i32>();
        let length = typed_array_arg.as_typed_array().byte_length() / size_of::<i32>();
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
        Self::add_all_typed_array_fast_callback_i32(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_isize(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !typed_array_arg.is_typed_array() {
            options.isolate.throw_error::<54, 54>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a first argument.\0",
            )));
            return 0.0;
        }
        let memory = typed_array_arg.as_typed_array().get_buffer().data().cast::<isize>();
        let length = typed_array_arg.as_typed_array().byte_length() / size_of::<isize>();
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
        Self::add_all_typed_array_fast_callback_isize(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_u8(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !typed_array_arg.is_typed_array() {
            options.isolate.throw_error::<54, 54>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a first argument.\0",
            )));
            return 0.0;
        }
        let memory = typed_array_arg.as_typed_array().get_buffer().data().cast::<u8>();
        let length = typed_array_arg.as_typed_array().byte_length();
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
        Self::add_all_typed_array_fast_callback_u8(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_u32(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !typed_array_arg.is_typed_array() {
            options.isolate.throw_error::<54, 54>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a first argument.\0",
            )));
            return 0.0;
        }
        let memory = typed_array_arg.as_typed_array().get_buffer().data().cast::<u32>();
        let length = typed_array_arg.as_typed_array().byte_length() / size_of::<u32>();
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
        Self::add_all_typed_array_fast_callback_u32(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_fast_callback_usize(
        receiver: Local<Object>,
        typed_array_arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0.0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        if !typed_array_arg.is_typed_array() {
            options.isolate.throw_error::<54, 54>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a first argument.\0",
            )));
            return 0.0;
        }
        let memory = typed_array_arg.as_typed_array().get_buffer().data().cast::<usize>();
        let length = typed_array_arg.as_typed_array().byte_length() / size_of::<usize>();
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
        Self::add_all_typed_array_fast_callback_usize(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn add_all_typed_array_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 {
            isolate.throw_error::<42, 42>(Ptr::new(rt::literal(b"This method expects at least 1 arguments.\0")));
            return;
        }
        if !info.index(0).is_typed_array() {
            isolate.throw_error::<55, 55>(Ptr::new(rt::literal(
                b"This method expects a TypedArray as a second argument.\0",
            )));
            return;
        }
        let typed_array_arg = info.index(0).as_typed_array();
        let length = typed_array_arg.length();
        let data = rt::scoped(typed_array_arg.get_buffer().get_backing_store()).0.data();
        if typed_array_arg.is_uint8_array()
            || typed_array_arg.is_int32_array()
            || typed_array_arg.is_uint32_array()
            || typed_array_arg.is_bigint64_array()
            || typed_array_arg.is_big_uint64_array()
        {
            let mut sum: isize = 0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if typed_array_arg.is_uint8_array() {
                    sum = sum.wrapping_add(*data.cast::<u8>().offset(i as isize) as isize);
                } else if typed_array_arg.is_int32_array() {
                    sum = sum.wrapping_add(*data.cast::<i32>().offset(i as isize) as isize);
                } else if typed_array_arg.is_uint32_array() {
                    sum = sum.wrapping_add(*data.cast::<u32>().offset(i as isize) as isize);
                } else if typed_array_arg.is_bigint64_array() {
                    sum = sum.wrapping_add(*data.cast::<isize>().offset(i as isize));
                } else if typed_array_arg.is_big_uint64_array() {
                    sum = sum.wrapping_add(*data.cast::<usize>().offset(i as isize) as isize);
                }
                i = i.wrapping_add(1);
            }
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, sum as f64));
        } else if typed_array_arg.is_float32_array() || typed_array_arg.is_float64_array() {
            let mut sum: f64 = 0.0;
            let mut i: u32 = 0;
            while (i as usize) < length {
                if typed_array_arg.is_float32_array() {
                    sum += *data.cast::<f32>().offset(i as isize) as f64;
                } else if typed_array_arg.is_float64_array() {
                    sum += *data.cast::<f64>().offset(i as isize);
                }
                i = i.wrapping_add(1);
            }
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, sum));
        } else {
            isolate.throw_error::<34, 34>(Ptr::new(rt::literal(b"TypedArray type is not supported.\0")));
            return;
        }
    }

    pub unsafe fn add_all_typed_array_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::add_all_typed_array_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn add32_bit_int_fast_callback(
        receiver: Local<Object>,
        arg_i32: i32,
        arg_u32: u32,
        options: Ptr<FastApiCallbackOptions>,
    ) -> i32 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        arg_i32.wrapping_add(arg_u32 as i32)
    }

    pub unsafe fn add32_bit_int_fast_callback_plain(
        p0: usize,
        p1: i32,
        p2: u32,
        p3: *mut FastApiCallbackOptions,
    ) -> i32 {
        Self::add32_bit_int_fast_callback(rt::same_bytes(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn add32_bit_int_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if info.length() > 0 && info.index(0).is_number() {
            sum += Ptr::to(&mut info.index(0).int32_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 1 && info.index(1).is_number() {
            sum += Ptr::to(&mut info.index(1).uint32_value(isolate.get_current_context())).from_just_move() as f64;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, sum));
    }

    pub unsafe fn add32_bit_int_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::add32_bit_int_slow_callback(Ptr::new(p0))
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
        options: Ptr<FastApiCallbackOptions>,
    ) -> i32 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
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
        Self::add_all32_bit_int_fast_callback_8_args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, p7, p8, Ptr::new(p9))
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
        options: Ptr<FastApiCallbackOptions>,
    ) -> i32 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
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
        Self::add_all32_bit_int_fast_callback_6_args(rt::same_bytes(p0), p1, p2, p3, p4, p5, p6, Ptr::new(p7))
    }

    #[inline]
    pub unsafe fn add_all32_bit_int_fast_callback_5_args(
        receiver: Local<Object>,
        arg1_i32: i32,
        arg2_i32: i32,
        arg3_i32: i32,
        arg4_u32: u32,
        arg5_u32: u32,
        options: Ptr<FastApiCallbackOptions>,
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
        Self::add_all32_bit_int_fast_callback_5_args(rt::same_bytes(p0), p1, p2, p3, p4, p5, Ptr::new(p6))
    }

    #[inline]
    pub unsafe fn add_all32_bit_int_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        let mut sum: f64 = 0.0;
        if info.length() > 0 && info.index(0).is_number() {
            sum += Ptr::to(&mut info.index(0).int32_value(context)).from_just_move() as f64;
        }
        if info.length() > 1 && info.index(1).is_number() {
            sum += Ptr::to(&mut info.index(1).int32_value(context)).from_just_move() as f64;
        }
        if info.length() > 2 && info.index(2).is_number() {
            sum += Ptr::to(&mut info.index(2).int32_value(context)).from_just_move() as f64;
        }
        if info.length() > 3 && info.index(3).is_number() {
            sum += Ptr::to(&mut info.index(3).uint32_value(context)).from_just_move() as f64;
        }
        if info.length() > 4 && info.index(4).is_number() {
            sum += Ptr::to(&mut info.index(4).uint32_value(context)).from_just_move() as f64;
        }
        if info.length() > 5 && info.index(5).is_number() {
            sum += Ptr::to(&mut info.index(5).uint32_value(context)).from_just_move() as f64;
        }
        if info.length() > 7 && info.index(6).is_number() && info.index(7).is_number() {
            // info[6] and info[7] only get handled together, because we want to
            // have functions in the list of overloads with 6 parameters and with 8
            // parameters, but not with 7 parameters.
            sum += Ptr::to(&mut info.index(6).uint32_value(context)).from_just_move() as f64;
            sum += Ptr::to(&mut info.index(7).uint32_value(context)).from_just_move() as f64;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, sum));
    }

    pub unsafe fn add_all32_bit_int_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::add_all32_bit_int_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn add_all_annotate_fast_callback(
        receiver: Local<Object>,
        arg_i32: i32,
        arg_u32: u32,
        arg_i64: isize,
        arg_u64: usize,
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64 {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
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
        Self::add_all_annotate_fast_callback(rt::same_bytes(p0), p1, p2, p3, p4, Ptr::new(p5))
    }

    #[inline]
    pub unsafe fn add_all_annotate_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut sum: f64 = 0.0;
        if info.length() > 1 && info.index(1).is_number() {
            sum += Ptr::to(&mut info.index(1).int32_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 2 && info.index(2).is_number() {
            sum += Ptr::to(&mut info.index(2).uint32_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 3 && info.index(3).is_number() {
            sum += Ptr::to(&mut info.index(3).integer_value(isolate.get_current_context())).from_just_move() as f64;
        }
        if info.length() > 4 && info.index(4).is_number() {
            sum += Ptr::to(&mut info.index(4).integer_value(isolate.get_current_context())).from_just_move() as f64;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, sum));
    }

    pub unsafe fn add_all_annotate_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::add_all_annotate_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_i32(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: i32,
        options: Ptr<FastApiCallbackOptions>,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            _,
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
        Self::enforce_range_compare_i32(rt::same_bytes(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_isize(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: isize,
        options: Ptr<FastApiCallbackOptions>,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            _,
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
        Self::enforce_range_compare_isize(rt::same_bytes(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_u32(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: u32,
        options: Ptr<FastApiCallbackOptions>,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<u32, f64>,
            _,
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
        Self::enforce_range_compare_u32(rt::same_bytes(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_usize(
        receiver: Local<Object>,
        real_arg: f64,
        checked_arg: usize,
        options: Ptr<FastApiCallbackOptions>,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<usize, f64>,
            _,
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
        Self::enforce_range_compare_usize(rt::same_bytes(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_i32(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if info.length() > 0 && info.index(0).is_number() {
            real_arg = Ptr::to(&mut info.index(0).number_value(isolate.get_current_context())).from_just_move();
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            _,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: i32 = 0;
            if info.length() > 1 && info.index(1).is_number() {
                let checked_arg_as_double =
                    Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
                if is_value_in_range_for_numeric_type::<
                    _,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<i32, f64>,
                    _,
                    DstRangeRelationToSrcRangeImpl<i32, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_i32(checked_arg_as_double);
                }
            }
            Ptr::to(&mut info.get_return_value()).set_bool(rt::f64_to_i32(real_arg) == checked_arg);
        } else {
            info.get_isolate().throw_error::<23, 23>(Ptr::new(rt::literal(b"Argument out of range.\0")));
        }
    }

    pub unsafe fn enforce_range_compare_slow_callback_plain_i32(p0: *const FunctionCallbackInfo<Value>) {
        Self::enforce_range_compare_slow_callback_i32(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_isize(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if info.length() > 0 && info.index(0).is_number() {
            real_arg = Ptr::to(&mut info.index(0).number_value(isolate.get_current_context())).from_just_move();
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            _,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: isize = 0;
            if info.length() > 1 && info.index(1).is_number() {
                let checked_arg_as_double =
                    Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
                if is_value_in_range_for_numeric_type::<
                    _,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<isize, f64>,
                    _,
                    DstRangeRelationToSrcRangeImpl<isize, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_isize(checked_arg_as_double);
                }
            }
            Ptr::to(&mut info.get_return_value()).set_bool(rt::f64_to_isize(real_arg) == checked_arg);
        } else {
            info.get_isolate().throw_error::<23, 23>(Ptr::new(rt::literal(b"Argument out of range.\0")));
        }
    }

    pub unsafe fn enforce_range_compare_slow_callback_plain_isize(p0: *const FunctionCallbackInfo<Value>) {
        Self::enforce_range_compare_slow_callback_isize(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_u32(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if info.length() > 0 && info.index(0).is_number() {
            real_arg = Ptr::to(&mut info.index(0).number_value(isolate.get_current_context())).from_just_move();
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<u32, f64>,
            _,
            DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: u32 = 0;
            if info.length() > 1 && info.index(1).is_number() {
                let checked_arg_as_double =
                    Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
                if is_value_in_range_for_numeric_type::<
                    _,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<u32, f64>,
                    _,
                    DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_u32(checked_arg_as_double);
                }
            }
            Ptr::to(&mut info.get_return_value()).set_bool(rt::f64_to_u32(real_arg) == checked_arg);
        } else {
            info.get_isolate().throw_error::<23, 23>(Ptr::new(rt::literal(b"Argument out of range.\0")));
        }
    }

    pub unsafe fn enforce_range_compare_slow_callback_plain_u32(p0: *const FunctionCallbackInfo<Value>) {
        Self::enforce_range_compare_slow_callback_u32(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn enforce_range_compare_slow_callback_usize(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut real_arg: f64 = 0.0;
        if info.length() > 0 && info.index(0).is_number() {
            real_arg = Ptr::to(&mut info.index(0).number_value(isolate.get_current_context())).from_just_move();
        }
        // Special range checks for int64 and uint64. uint64_max rounds to 2^64 when
        // converted to double, so 2^64 would be considered within uint64 range even
        // though it's not. For int64 the same happens with 2^63.
        let in_range = is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<usize, f64>,
            _,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(real_arg);
        if in_range {
            let mut checked_arg: usize = 0;
            if info.length() > 1 && info.index(1).is_number() {
                let checked_arg_as_double =
                    Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
                if is_value_in_range_for_numeric_type::<
                    _,
                    { IS_SUPPORTED },
                    IsValueInRangeFastOp<usize, f64>,
                    _,
                    DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
                >(checked_arg_as_double)
                {
                    checked_arg = rt::f64_to_usize(checked_arg_as_double);
                }
            }
            Ptr::to(&mut info.get_return_value()).set_bool(rt::f64_to_usize(real_arg) == checked_arg);
        } else {
            info.get_isolate().throw_error::<23, 23>(Ptr::new(rt::literal(b"Argument out of range.\0")));
        }
    }

    pub unsafe fn enforce_range_compare_slow_callback_plain_usize(p0: *const FunctionCallbackInfo<Value>) {
        Self::enforce_range_compare_slow_callback_usize(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn clamp_compare_compute_i32(in_range: bool, real_arg: f64, mut checked_arg: i32) -> f64 {
        if V8_FLAGS.fuzzing.to_value() {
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
                check_le!(diff, 0.5, c"diff <= 0.5");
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
        if V8_FLAGS.fuzzing.to_value() {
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
                check_le!(diff, 0.5, c"diff <= 0.5");
                if diff == 0.0 {
                    // Check if rounding towards nearest even number happened.
                    check_eq!(0, checked_arg % 2, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                check_eq!(rt::f64_to_isize(real_arg), checked_arg, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn clamp_compare_compute_u32(in_range: bool, real_arg: f64, mut checked_arg: u32) -> f64 {
        if V8_FLAGS.fuzzing.to_value() {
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
                check_le!(diff, 0.5, c"diff <= 0.5");
                if diff == 0.0 {
                    // Check if rounding towards nearest even number happened.
                    check_eq_4!(0, checked_arg % 2, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                check_eq!(rt::f64_to_u32(real_arg), checked_arg, c"static_cast<IntegerT>(real_arg) == checked_arg");
            }
        }
        checked_arg as f64
    }

    #[inline]
    pub unsafe fn clamp_compare_compute_usize(in_range: bool, real_arg: f64, mut checked_arg: usize) -> f64 {
        if V8_FLAGS.fuzzing.to_value() {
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
                check_le!(diff, 0.5, c"diff <= 0.5");
                if diff == 0.0 {
                    // Check if rounding towards nearest even number happened.
                    check_eq_2!(0, checked_arg % 2, c"0 == checked_arg % 2");
                } else if checked_arg % 2 == 1 {
                    // Behave as if rounding towards nearest even number *has*
                    // happened (as it does on the fast path).
                    checked_arg = checked_arg.wrapping_add(1);
                }
            } else {
                check_eq!(rt::f64_to_usize(real_arg), checked_arg, c"static_cast<IntegerT>(real_arg) == checked_arg");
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
        options: Ptr<FastApiCallbackOptions>,
    ) -> f64
    where
        Self: ClampCompareCompute<IntegerT>,
    {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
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
        Self::clamp_compare(rt::same_bytes(p0), p1, p2, p3, Ptr::new(p4))
    }

    pub unsafe fn clamp_compare_plain_isize(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: isize,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::clamp_compare(rt::same_bytes(p0), p1, p2, p3, Ptr::new(p4))
    }

    pub unsafe fn clamp_compare_plain_u32(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: u32,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::clamp_compare(rt::same_bytes(p0), p1, p2, p3, Ptr::new(p4))
    }

    pub unsafe fn clamp_compare_plain_usize(
        p0: usize,
        p1: bool,
        p2: f64,
        p3: usize,
        p4: *mut FastApiCallbackOptions,
    ) -> f64 {
        Self::clamp_compare(rt::same_bytes(p0), p1, p2, p3, Ptr::new(p4))
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_i32(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if info.length() > 1 && info.index(1).is_number() {
            real_arg = Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if info.length() > 2 && info.index(2).is_number() {
            checked_arg_dbl = info.index(2).as_number().value();
        }
        let in_range = info.index(0).is_boolean()
            && info.index(0).boolean_value(isolate)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<i32, f64>,
                _,
                DstRangeRelationToSrcRangeImpl<i32, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<i32, f64>,
                _,
                DstRangeRelationToSrcRangeImpl<i32, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: i32 = i32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_i32(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_i32(in_range, real_arg, checked_arg);
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, result));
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
                rt::f64_to_i32(*clamp(
                    real_arg.p(),
                    Ptr::to(&mut (lower_bound as f64)),
                    Ptr::to(&mut (upper_bound as f64)),
                ))
            };
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_i32(isolate, clamped));
        }
    }

    pub unsafe fn clamp_compare_slow_callback_plain_i32(p0: *const FunctionCallbackInfo<Value>) {
        Self::clamp_compare_slow_callback_i32(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_isize(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if info.length() > 1 && info.index(1).is_number() {
            real_arg = Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if info.length() > 2 && info.index(2).is_number() {
            checked_arg_dbl = info.index(2).as_number().value();
        }
        let in_range = info.index(0).is_boolean()
            && info.index(0).boolean_value(isolate)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                _,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<isize, f64>,
                _,
                DstRangeRelationToSrcRangeImpl<isize, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: isize = isize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_isize(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_isize(in_range, real_arg, checked_arg);
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, result));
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
                rt::f64_to_isize(*clamp(
                    real_arg.p(),
                    Ptr::to(&mut (lower_bound as f64)),
                    Ptr::to(&mut (upper_bound as f64)),
                ))
            };
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, clamped as f64));
        }
    }

    pub unsafe fn clamp_compare_slow_callback_plain_isize(p0: *const FunctionCallbackInfo<Value>) {
        Self::clamp_compare_slow_callback_isize(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_u32(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if info.length() > 1 && info.index(1).is_number() {
            real_arg = Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if info.length() > 2 && info.index(2).is_number() {
            checked_arg_dbl = info.index(2).as_number().value();
        }
        let in_range = info.index(0).is_boolean()
            && info.index(0).boolean_value(isolate)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<u32, f64>,
                _,
                DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<u32, f64>,
                _,
                DstRangeRelationToSrcRangeImplUnsigned<u32, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: u32 = u32::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_u32(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_u32(in_range, real_arg, checked_arg);
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, result));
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
                rt::f64_to_u32(*clamp(
                    real_arg.p(),
                    Ptr::to(&mut (lower_bound as f64)),
                    Ptr::to(&mut (upper_bound as f64)),
                ))
            };
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_u32(isolate, clamped));
        }
    }

    pub unsafe fn clamp_compare_slow_callback_plain_u32(p0: *const FunctionCallbackInfo<Value>) {
        Self::clamp_compare_slow_callback_u32(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn clamp_compare_slow_callback_usize(info: Ptr<FunctionCallbackInfo<Value>>) {
        // DCHECK(i::validate_callback_info(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let mut real_arg: f64 = 0.0;
        if info.length() > 1 && info.index(1).is_number() {
            real_arg = Ptr::to(&mut info.index(1).number_value(isolate.get_current_context())).from_just_move();
        }
        let mut checked_arg_dbl: f64 = f64::MAX;
        if info.length() > 2 && info.index(2).is_number() {
            checked_arg_dbl = info.index(2).as_number().value();
        }
        let in_range = info.index(0).is_boolean()
            && info.index(0).boolean_value(isolate)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<usize, f64>,
                _,
                DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
            >(real_arg)
            && is_value_in_range_for_numeric_type::<
                _,
                { IS_SUPPORTED },
                IsValueInRangeFastOp<usize, f64>,
                _,
                DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
            >(checked_arg_dbl);
        let mut checked_arg: usize = usize::MAX;
        if in_range {
            if checked_arg_dbl != f64::MAX {
                checked_arg = rt::f64_to_usize(checked_arg_dbl);
            }
            let result = Self::clamp_compare_compute_usize(in_range, real_arg, checked_arg);
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, result));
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
                rt::f64_to_usize(*clamp(
                    real_arg.p(),
                    Ptr::to(&mut (lower_bound as f64)),
                    Ptr::to(&mut (upper_bound as f64)),
                ))
            };
            Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, clamped as f64));
        }
    }

    pub unsafe fn clamp_compare_slow_callback_plain_usize(p0: *const FunctionCallbackInfo<Value>) {
        Self::clamp_compare_slow_callback_usize(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn check_restricted_float32_fast_callback(
        receiver: Local<Object>,
        param: f32,
        options: Ptr<FastApiCallbackOptions>,
    ) {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        check!(isfinite(param), c"std::isfinite(param)");
    }

    pub unsafe fn check_restricted_float32_fast_callback_plain(p0: usize, p1: f32, p2: *mut FastApiCallbackOptions) {
        Self::check_restricted_float32_fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn check_restricted_float64_fast_callback(
        receiver: Local<Object>,
        param: f64,
        options: Ptr<FastApiCallbackOptions>,
    ) {
        let self_ = Self::unwrap_object(receiver);
        check_not_null!(self_, c"(self) != nullptr");
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        check!(isfinite_f64(param), c"std::isfinite(param)");
    }

    pub unsafe fn check_restricted_float64_fast_callback_plain(p0: usize, p1: f64, p2: *mut FastApiCallbackOptions) {
        Self::check_restricted_float64_fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn check_restricted_float32_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 || !info.index(0).is_number() {
            isolate.throw_error::<27, 27>(Ptr::new(rt::literal(b"Argument must be a number.\0")));
            return;
        }
        let param = Ptr::to(&mut info.index(0).number_value(isolate.get_current_context())).from_just_move() as f32;
        if !isfinite(param) {
            isolate.throw_error::<34, 34>(Ptr::new(rt::literal(b"Argument must be a finite number.\0")));
        }
    }

    pub unsafe fn check_restricted_float32_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::check_restricted_float32_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn check_restricted_float64_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 || !info.index(0).is_number() {
            isolate.throw_error::<27, 27>(Ptr::new(rt::literal(b"Argument must be a number.\0")));
            return;
        }
        let param = Ptr::to(&mut info.index(0).number_value(isolate.get_current_context())).from_just_move();
        if !isfinite_f64(param) {
            isolate.throw_error::<34, 34>(Ptr::new(rt::literal(b"Argument must be a finite number.\0")));
        }
    }

    pub unsafe fn check_restricted_float64_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::check_restricted_float64_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn is_fast_c_api_object_fast_callback(
        receiver: Local<Object>,
        arg: Local<Value>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(false, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        if !arg.is_object() {
            return false;
        }
        let object = arg.as_();
        if !Self::is_valid_api_object(object) {
            return false;
        }
        let isolate = options.isolate;
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        PerIsolateData::get(isolate)
            .get_test_api_object_ctor()
            .is_leaf_template_for_api_object(Local::from_local_object(object))
    }

    pub unsafe fn is_fast_c_api_object_fast_callback_plain(
        p0: usize,
        p1: usize,
        p2: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::is_fast_c_api_object_fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn is_fast_c_api_object_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut result = false;
        if info.length() < 1 {
            info.get_isolate().throw_error::<54, 54>(Ptr::new(rt::literal(
                b"is_valid_api_object should be called with an argument\0",
            )));
            return;
        }
        if info.index(0).is_object() {
            let object = info.index(0).as_();
            if !Self::is_valid_api_object(object) {
                result = false;
            } else {
                result = PerIsolateData::get(info.get_isolate())
                    .get_test_api_object_ctor()
                    .is_leaf_template_for_api_object(Local::from_local_object(object));
            }
        }
        Ptr::to(&mut info.get_return_value()).set_bool(result);
    }

    pub unsafe fn is_fast_c_api_object_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::is_fast_c_api_object_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn call_to_number_fast_callback(
        receiver: Local<Object>,
        arg: Local<Object>,
        options: Ptr<FastApiCallbackOptions>,
    ) {
        let self_ = Self::unwrap_object(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
            options.isolate.throw_error::<64, 64>(Ptr::new(rt::literal(
                b"This method is not defined on objects inheriting from FastCAPI.\0",
            )));
            return;
        }
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
        use_!(Use::new(Ptr::to(&mut arg.to_number(options.isolate.get_current_context()))));
    }

    pub unsafe fn call_to_number_fast_callback_plain(p0: usize, p1: usize, p2: *mut FastApiCallbackOptions) {
        Self::call_to_number_fast_callback(rt::same_bytes(p0), rt::same_bytes(p1), Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn call_to_number_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        if info.length() < 1 {
            info.get_isolate().throw_error::<54, 54>(Ptr::new(rt::literal(
                b"is_valid_api_object should be called with an argument\0",
            )));
            return;
        }
        use_!(Use::new(Ptr::to(&mut info.index(0).to_number(info.get_isolate().get_current_context()))));
    }

    pub unsafe fn call_to_number_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::call_to_number_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn test_wasm_memory_fast_callback(
        receiver: Local<Object>,
        address: u32,
        options: Ptr<FastApiCallbackOptions>,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(false, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        if V8_FLAGS.fuzzing.to_value() {
            return true;
        }
        let isolate = Isolate::get_current();
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let context = isolate.get_current_context();
        let mem_string = Ptr::to(&mut String::new_from_utf8(isolate, c"wasm_memory".p(), NewStringType::Normal, -1))
            .to_local_checked();
        let mut mem = Local::<Value>::new();
        if !receiver.get(context, Local::from_local(mem_string)).to_local(mem.p()) {
            isolate.throw_error::<78, 78>(Ptr::new(rt::literal(
                b"wasm_memory was used when the WebAssembly.Memory was not set on the receiver.\0",
            )));
            return true;
        }
        if !mem.is_wasm_memory_object() {
            isolate.throw_error::<57, 57>(Ptr::new(rt::literal(
                b"wasm_memory property is not a WebAssembly.Memory object.\0",
            )));
            return true;
        }
        let wasm_memory = mem.as_wasm_memory_object();
        let buffer = wasm_memory.get_buffer();
        if address as usize >= buffer.byte_length() {
            isolate.throw_error::<39, 39>(Ptr::new(rt::literal(b"Address out of bounds for Wasm memory.\0")));
            return true;
        }
        *buffer.data().cast::<u8>().offset(address as isize).m() = 42;
        true
    }

    pub unsafe fn test_wasm_memory_fast_callback_plain(p0: usize, p1: u32, p2: *mut FastApiCallbackOptions) -> bool {
        Self::test_wasm_memory_fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn test_wasm_memory_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        info.get_isolate().throw_error::<32, 32>(Ptr::new(rt::literal(b"should be unreachable from wasm\0")));
    }

    pub unsafe fn test_wasm_memory_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::test_wasm_memory_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn assert_is_external(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        let value = info.index(0);
        if !value.is_external() {
            info.get_isolate().throw_error::<25, 25>(Ptr::new(rt::literal(b"Did not get an external.\0")));
        }
    }

    pub unsafe fn assert_is_external_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::assert_is_external(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn get_pointer_fast_callback(
        receiver: Local<Object>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> Ptr<rt::c_void> {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(Ptr::null(), self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        if V8_FLAGS.fuzzing.to_value() {
            return Ptr::null();
        }
        self_.cast()
    }

    pub unsafe fn get_pointer_fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> *mut rt::c_void {
        Self::get_pointer_fast_callback(rt::same_bytes(p0), Ptr::new(p1)).raw()
    }

    #[inline]
    pub unsafe fn get_pointer_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if V8_FLAGS.fuzzing.to_value() {
            Ptr::to(&mut info.get_return_value()).set_local(null(isolate));
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(External::make(isolate, self_.cast(), FAST_API_POINTER_TAG));
    }

    pub unsafe fn get_pointer_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::get_pointer_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn get_null_pointer_fast_callback(
        receiver: Local<Object>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> Ptr<rt::c_void> {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(Ptr::null(), self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        Ptr::null()
    }

    pub unsafe fn get_null_pointer_fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> *mut rt::c_void {
        Self::get_null_pointer_fast_callback(rt::same_bytes(p0), Ptr::new(p1)).raw()
    }

    #[inline]
    pub unsafe fn get_null_pointer_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        Ptr::to(&mut info.get_return_value()).set_local(null(isolate));
    }

    pub unsafe fn get_null_pointer_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::get_null_pointer_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn pass_pointer_fast_callback(
        receiver: Local<Object>,
        pointer: Ptr<rt::c_void>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> Ptr<rt::c_void> {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(Ptr::null(), self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        pointer
    }

    pub unsafe fn pass_pointer_fast_callback_plain(
        p0: usize,
        p1: *mut rt::c_void,
        p2: *mut FastApiCallbackOptions,
    ) -> *mut rt::c_void {
        Self::pass_pointer_fast_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2)).raw()
    }

    #[inline]
    pub unsafe fn pass_pointer_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.length() != 1 {
            info.get_isolate()
                .throw_error::<43, 43>(Ptr::new(rt::literal(b"Invalid number of arguments, expected one.\0")));
            return;
        }
        let maybe_external = info.index(0).as__2();
        if (*maybe_external.arrow()).is_null() {
            Ptr::to(&mut info.get_return_value()).set_local(maybe_external);
            return;
        }
        if !maybe_external.is_external() {
            info.get_isolate().throw_error::<25, 25>(Ptr::new(rt::literal(b"Did not get an external.\0")));
            return;
        }
        let external = info.index(0).as_external();
        Ptr::to(&mut info.get_return_value()).set_local(external);
    }

    pub unsafe fn pass_pointer_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::pass_pointer_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn compare_pointers_fast_callback(
        receiver: Local<Object>,
        pointer_a: Ptr<rt::c_void>,
        pointer_b: Ptr<rt::c_void>,
        options: Ptr<FastApiCallbackOptions>,
    ) -> bool {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(false, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        pointer_a == pointer_b
    }

    pub unsafe fn compare_pointers_fast_callback_plain(
        p0: usize,
        p1: *mut rt::c_void,
        p2: *mut rt::c_void,
        p3: *mut FastApiCallbackOptions,
    ) -> bool {
        Self::compare_pointers_fast_callback(rt::same_bytes(p0), Ptr::new(p1), Ptr::new(p2), Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn compare_pointers_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.length() != 2 {
            info.get_isolate()
                .throw_error::<43, 43>(Ptr::new(rt::literal(b"Invalid number of arguments, expected two.\0")));
            return;
        }
        let value_a = info.index(0);
        let value_b = info.index(1);
        let pointer_a: Ptr<rt::c_void> = if (*value_a.arrow()).is_null() {
            Ptr::null()
        } else if value_a.is_external() {
            value_a.as_external().value(FAST_API_POINTER_TAG)
        } else {
            info.get_isolate()
                .throw_error::<44, 44>(Ptr::new(rt::literal(b"Did not get an external as first parameter.\0")));
            return;
        };
        let pointer_b: Ptr<rt::c_void> = if (*value_b.arrow()).is_null() {
            Ptr::null()
        } else if value_b.is_external() {
            value_b.as_external().value(FAST_API_POINTER_TAG)
        } else {
            info.get_isolate()
                .throw_error::<45, 45>(Ptr::new(rt::literal(b"Did not get an external as second parameter.\0")));
            return;
        };
        Ptr::to(&mut info.get_return_value()).set_bool(pointer_a == pointer_b);
    }

    pub unsafe fn compare_pointers_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::compare_pointers_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn sum_int64_fast_callback(
        receiver: Local<Object>,
        a: isize,
        b: isize,
        options: Ptr<FastApiCallbackOptions>,
    ) -> isize {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        a.wrapping_add(b)
    }

    pub unsafe fn sum_int64_fast_callback_plain(
        p0: usize,
        p1: isize,
        p2: isize,
        p3: *mut FastApiCallbackOptions,
    ) -> isize {
        Self::sum_int64_fast_callback(rt::same_bytes(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn convert_isize(value: f64, out_result: Ptr<isize>) -> bool {
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<isize, f64>,
            _,
            DstRangeRelationToSrcRangeImpl<isize, f64>,
        >(value)
        {
            return false;
        }
        *out_result.m() = rt::f64_to_isize(value);
        true
    }

    #[inline]
    pub unsafe fn convert_usize(value: f64, out_result: Ptr<usize>) -> bool {
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<usize, f64>,
            _,
            DstRangeRelationToSrcRangeImplUnsigned<usize, f64>,
        >(value)
        {
            return false;
        }
        *out_result.m() = rt::f64_to_usize(value);
        true
    }

    #[inline]
    pub unsafe fn sum_int64_as_number_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.length() != 2 {
            info.get_isolate()
                .throw_error::<43, 43>(Ptr::new(rt::literal(b"Invalid number of arguments, expected two.\0")));
            return;
        }
        let value_a = info.index(0);
        let value_b = info.index(1);
        if !value_a.is_number() {
            info.get_isolate()
                .throw_error::<41, 41>(Ptr::new(rt::literal(b"Did not get a number as first parameter.\0")));
            return;
        }
        let mut a: isize = 0;
        if !Self::convert_isize(value_a.as_number().value(), a.p()) {
            info.get_isolate().throw_error::<38, 38>(Ptr::new(rt::literal(b"First number is out of int64_t range.\0")));
            return;
        }
        if !value_b.is_number() {
            info.get_isolate()
                .throw_error::<42, 42>(Ptr::new(rt::literal(b"Did not get a number as second parameter.\0")));
            return;
        }
        let mut b: isize = 0;
        if !Self::convert_isize(value_b.as_number().value(), b.p()) {
            info.get_isolate()
                .throw_error::<39, 39>(Ptr::new(rt::literal(b"Second number is out of int64_t range.\0")));
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, a.wrapping_add(b) as f64));
    }

    pub unsafe fn sum_int64_as_number_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::sum_int64_as_number_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn sum_int64_as_bigint_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.length() != 2 {
            info.get_isolate()
                .throw_error::<43, 43>(Ptr::new(rt::literal(b"Invalid number of arguments, expected two.\0")));
            return;
        }
        let value_a = info.index(0);
        let value_b = info.index(1);
        let a: isize = if value_a.is_bigint() {
            value_a.as_bigint().int64_value(Ptr::null())
        } else {
            info.get_isolate()
                .throw_error::<41, 41>(Ptr::new(rt::literal(b"Did not get a BigInt as first parameter.\0")));
            return;
        };
        let b: isize = if value_b.is_bigint() {
            value_b.as_bigint().int64_value(Ptr::null())
        } else {
            info.get_isolate()
                .throw_error::<42, 42>(Ptr::new(rt::literal(b"Did not get a BigInt as second parameter.\0")));
            return;
        };
        Ptr::to(&mut info.get_return_value()).set_local(BigInt::make(isolate, a.wrapping_add(b)));
    }

    pub unsafe fn sum_int64_as_bigint_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::sum_int64_as_bigint_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn sum_uint64_fast_callback(
        receiver: Local<Object>,
        a: usize,
        b: usize,
        options: Ptr<FastApiCallbackOptions>,
    ) -> usize {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        // This CHECK here is unnecessary, but it keeps this function from getting
        // merged with `sumInt64FastCallback`. There is a test which relies on
        // `sumUint64FastCallback` and `sumInt64FastCallback` being different call
        // targets.
        check_gt!(self_.fast_call_count, 0, c"self->fast_call_count_ > 0");
        a.wrapping_add(b)
    }

    pub unsafe fn sum_uint64_fast_callback_plain(
        p0: usize,
        p1: usize,
        p2: usize,
        p3: *mut FastApiCallbackOptions,
    ) -> usize {
        Self::sum_uint64_fast_callback(rt::same_bytes(p0), p1, p2, Ptr::new(p3))
    }

    #[inline]
    pub unsafe fn sum_uint64_as_number_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.length() != 2 {
            info.get_isolate()
                .throw_error::<43, 43>(Ptr::new(rt::literal(b"Invalid number of arguments, expected two.\0")));
            return;
        }
        let value_a = info.index(0);
        let value_b = info.index(1);
        if !value_a.is_number() {
            info.get_isolate()
                .throw_error::<41, 41>(Ptr::new(rt::literal(b"Did not get a number as first parameter.\0")));
            return;
        }
        let mut a: usize = 0;
        if !Self::convert_usize(value_a.as_number().value(), a.p()) {
            info.get_isolate()
                .throw_error::<39, 39>(Ptr::new(rt::literal(b"First number is out of uint64_t range.\0")));
            return;
        }
        if !value_b.is_number() {
            info.get_isolate()
                .throw_error::<42, 42>(Ptr::new(rt::literal(b"Did not get a number as second parameter.\0")));
            return;
        }
        let mut b: usize = 0;
        if !Self::convert_usize(value_b.as_number().value(), b.p()) {
            info.get_isolate()
                .throw_error::<40, 40>(Ptr::new(rt::literal(b"Second number is out of uint64_t range.\0")));
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_f64(isolate, a.wrapping_add(b) as f64));
    }

    pub unsafe fn sum_uint64_as_number_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::sum_uint64_as_number_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn sum_uint64_as_bigint_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.length() != 2 {
            info.get_isolate()
                .throw_error::<43, 43>(Ptr::new(rt::literal(b"Invalid number of arguments, expected two.\0")));
            return;
        }
        let value_a = info.index(0);
        let value_b = info.index(1);
        let a: usize = if value_a.is_bigint() {
            value_a.as_bigint().uint64_value(Ptr::null())
        } else {
            info.get_isolate()
                .throw_error::<41, 41>(Ptr::new(rt::literal(b"Did not get a BigInt as first parameter.\0")));
            return;
        };
        let b: usize = if value_b.is_bigint() {
            value_b.as_bigint().uint64_value(Ptr::null())
        } else {
            info.get_isolate()
                .throw_error::<42, 42>(Ptr::new(rt::literal(b"Did not get a BigInt as second parameter.\0")));
            return;
        };
        Ptr::to(&mut info.get_return_value()).set_local(BigInt::new_from_unsigned(isolate, a.wrapping_add(b)));
    }

    pub unsafe fn sum_uint64_as_bigint_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::sum_uint64_as_bigint_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn attribute_getter_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let self_ = Self::unwrap_object(info.this_());
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        Ptr::to(&mut info.get_return_value()).set_i32(self_.attribute_value);
    }

    pub unsafe fn attribute_getter_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::attribute_getter_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn attribute_getter_fast_callback(receiver: Local<Object>, options: Ptr<FastApiCallbackOptions>) -> i32 {
        let self_ = Self::unwrap_object(receiver);
        check_self_or_throw_fast_options!(0, self_, options);
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        self_.attribute_value
    }

    pub unsafe fn attribute_getter_fast_callback_plain(p0: usize, p1: *mut FastApiCallbackOptions) -> i32 {
        Self::attribute_getter_fast_callback(rt::same_bytes(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn attribute_setter_slow_callback(info: Ptr<FunctionCallbackInfo<Value>>) {
        let self_ = Self::unwrap_object(info.this_());
        self_.m().slow_call_count = self_.slow_call_count.wrapping_add(1);
        if info.length() < 1 || !info.index(0).is_number() {
            info.get_isolate()
                .throw_error::<47, 47>(Ptr::new(rt::literal(b"The attribute requires a number as a new value\0")));
            return;
        }
        let double_val =
            Ptr::to(&mut info.index(0).number_value(info.get_isolate().get_current_context())).from_just_move();
        if !is_value_in_range_for_numeric_type::<
            _,
            { IS_SUPPORTED },
            IsValueInRangeFastOp<i32, f64>,
            _,
            DstRangeRelationToSrcRangeImpl<i32, f64>,
        >(double_val)
        {
            info.get_isolate()
                .throw_error::<49, 49>(Ptr::new(rt::literal(b"New value of attribute is not within int32 range\0")));
            return;
        }
        self_.m().attribute_value = rt::f64_to_i32(double_val);
    }

    pub unsafe fn attribute_setter_slow_callback_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::attribute_setter_slow_callback(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn attribute_setter_fast_callback(
        receiver: Local<Object>,
        value: i32,
        options: Ptr<FastApiCallbackOptions>,
    ) {
        let self_ = Self::unwrap_object(receiver);
        if self_.is_null() {
            let _handle_scope = rt::scoped(HandleScope::new(options.isolate));
            options.isolate.throw_error::<64, 64>(Ptr::new(rt::literal(
                b"This method is not defined on objects inheriting from FastCAPI.\0",
            )));
            return;
        }
        self_.m().fast_call_count = self_.fast_call_count.wrapping_add(1);
        self_.m().attribute_value = value;
    }

    pub unsafe fn attribute_setter_fast_callback_plain(p0: usize, p1: i32, p2: *mut FastApiCallbackOptions) {
        Self::attribute_setter_fast_callback(rt::same_bytes(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn fast_call_count_with_info(info: Ptr<FunctionCallbackInfo<Value>>) {
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_i32(info.get_isolate(), self_.fast_call_count()));
    }

    pub unsafe fn fast_call_count_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::fast_call_count_with_info(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn slow_call_count_with_info(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        Ptr::to(&mut info.get_return_value()).set_local(Number::make_i32(info.get_isolate(), self_.slow_call_count()));
    }

    pub unsafe fn slow_call_count_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::slow_call_count_with_info(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn reset_counts_with_info(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        self_.reset_counts();
        Ptr::to(&mut info.get_return_value()).set_local(undefined(info.get_isolate()));
    }

    pub unsafe fn reset_counts_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::reset_counts_with_info(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn supports_fp_params(info: Ptr<FunctionCallbackInfo<Value>>) {
        rt::dcheck!(validate_callback_info_value(info));
        let self_ = Self::unwrap_object(info.this_());
        check_self_or_throw_slow!(self_, info);
        Ptr::to(&mut info.get_return_value()).set_bool(self_.supports_fp_params);
    }

    pub unsafe fn supports_fp_params_plain(p0: *const FunctionCallbackInfo<Value>) {
        Self::supports_fp_params(Ptr::new(p0))
    }

    #[inline]
    pub unsafe fn fast_call_count(self) -> i32 { self.fast_call_count }

    #[inline]
    pub unsafe fn slow_call_count(self) -> i32 { self.slow_call_count }

    #[inline]
    pub unsafe fn reset_counts(&self) {
        self.m().fast_call_count = 0;
        self.m().slow_call_count = 0;
    }

    pub const V8_WRAPPER_OBJECT_INDEX: i32 = 1;

    #[inline]
    pub unsafe fn is_valid_api_object(object: Local<Object>) -> bool {
        if object.is_int32() {
            return false;
        }
        let instance_type = Internals::get_instance_type(ValueHelper::value_as_address(object.deref()));
        is_in_range(
            instance_type,
            crate::instance_types::api::kFirstJSApiObjectType,
            crate::instance_types::api::kLastJSApiObjectType,
        ) || instance_type == crate::instance_types::api::kJSSpecialApiObjectType
    }

    #[inline]
    pub unsafe fn unwrap_object(object: Local<Object>) -> Ptr<Self> {
        if !Self::is_valid_api_object(object) {
            return Ptr::null();
        }
        if object.internal_field_count() <= Self::V8_WRAPPER_OBJECT_INDEX {
            return Ptr::null();
        }
        let wrapped = object
            .get_aligned_pointer_from_internal_field(Self::V8_WRAPPER_OBJECT_INDEX, FAST_C_API_TAG)
            .cast::<Self>();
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
    pub unsafe fn instance() -> Ptr<Self> { FAST_C_API_OBJECT.p() }
}

pub unsafe fn create_fast_capi_object(info: Ptr<FunctionCallbackInfo<Value>>) {
    rt::dcheck!(validate_callback_info_value(info));
    if !info.is_construct_call() {
        info.get_isolate()
            .throw_error::<46, 46>(Ptr::new(rt::literal(b"FastCAPI helper must be constructed with new.\0")));
        return;
    }
    let api_object = info.this_();
    api_object.set_aligned_pointer_in_internal_field(
        FastCApiObject::V8_WRAPPER_OBJECT_INDEX,
        FAST_C_API_OBJECT.p().cast(),
        FAST_C_API_TAG,
    );
    api_object.set_accessor_property(
        Local::from_local(String::new_from_utf8_literal_with_type::<19, 19>(
            info.get_isolate(),
            Ptr::new(rt::literal(b"supports_fp_params\0")),
            NewStringType::Normal,
        )),
        Ptr::to(
            &mut FunctionTemplate::make(
                info.get_isolate(),
                Some(FastCApiObject::supports_fp_params_plain),
                Local::new(),
                Local::new(),
                0,
                ConstructorBehavior::Allow,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )
            .get_function(
                Ptr::to(&mut api_object.get_creation_context_with_isolate(info.get_isolate())).to_local_checked(),
            ),
        )
        .to_local_checked(),
        Local::new(),
        NONE,
    );
}

pub unsafe fn create_fast_capi_object_plain(p0: *const FunctionCallbackInfo<Value>) {
    create_fast_capi_object(Ptr::new(p0))
}

impl Shell {
    pub unsafe fn create_test_fast_c_api_template(isolate: Ptr<Isolate>) -> Local<FunctionTemplate> {
        let api_obj_ctor = FunctionTemplate::make(
            isolate,
            Some(create_fast_capi_object_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        PerIsolateData::get(isolate).set_test_api_object_ctor(api_obj_ctor);
        let signature = Signature::make(isolate, api_obj_ctor);
        if THROW_NO_FALLBACK_FUNC_GUARD.begin() {
            *THROW_NO_FALLBACK_FUNC.p().m() = CFunction::make::<unsafe fn(usize) -> i32, _, _, _>(
                Some(FastCApiObject::throw_no_fallback_fast_callback_plain),
                Int64Representation::Number,
            );
            THROW_NO_FALLBACK_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"throw_no_fallback".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::throw_fallback_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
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
            *COPY_STR_FUNC.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *const FastOneByteString, usize, *mut FastApiCallbackOptions),
                    Ptr<FastOneByteString>,
                    Local<Object>,
                    _,
                >(Some(FastCApiObject::copy_string_fast_callback_plain), Int64Representation::Number);
            COPY_STR_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"copy_string".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::copy_string_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_C_FUNC.p().m() =
                CFunction::make::<
                    unsafe fn(usize, i32, u32, isize, usize, f32, f64, *mut FastApiCallbackOptions) -> f64,
                    _,
                    _,
                    _,
                >(Some(FastCApiObject::add_all_fast_callback_plain), Int64Representation::Number);
            ADD_ALL_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *FAST_SETTER.p().m() = CFunction::make::<unsafe fn(usize, i32, *mut FastApiCallbackOptions), (), Object, i32>(
                Some(FastCApiObject::attribute_setter_fast_callback_plain),
                Int64Representation::Number,
            );
            FAST_SETTER_GUARD.end();
        }
        if FAST_GETTER_GUARD.begin() {
            *FAST_GETTER.p().m() = CFunction::make::<
                unsafe fn(usize, *mut FastApiCallbackOptions) -> i32,
                i32,
                Object,
                Ptr<FastApiCallbackOptions>,
            >(
                Some(FastCApiObject::attribute_getter_fast_callback_plain),
                Int64Representation::Number,
            );
            FAST_GETTER_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_accessor_property(
            Local::from_local(
                Ptr::to(&mut String::new_from_utf8(isolate, c"fast_attribute".p(), NewStringType::Normal, -1))
                    .to_local_checked(),
            ),
            FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::attribute_getter_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
                Some(FastCApiObject::attribute_setter_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_SEQ_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Object>, _>(
                Some(FastCApiObject::add_all_sequence_fast_callback_plain),
                Int64Representation::Number,
            );
            ADD_ALL_SEQ_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_sequence".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_sequence_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Value>, _>(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_u8),
                Int64Representation::Number,
            );
            ADD_ALL_UINT8_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_uint8_typed_array".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_INT32_TYPED_ARRAY_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Value>, _>(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_i32),
                Int64Representation::Number,
            );
            ADD_ALL_INT32_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_int32_typed_array".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_INT64_TYPED_ARRAY_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Value>, _>(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_isize),
                Int64Representation::Number,
            );
            ADD_ALL_INT64_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_int64_typed_array".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Value>, _>(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_usize),
                Int64Representation::Number,
            );
            ADD_ALL_UINT64_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_uint64_typed_array".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Value>, _>(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_u32),
                Int64Representation::Number,
            );
            ADD_ALL_UINT32_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_uint32_typed_array".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Value>, _>(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_f32),
                Int64Representation::Number,
            );
            ADD_ALL_FLOAT32_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_float32_typed_array".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_NO_OPTIONS_C_FUNC.p().m() =
                CFunction::make::<unsafe fn(usize, i32, u32, isize, usize, f32, f64) -> f64, f64, _, _>(
                    Some(FastCApiObject::add_all_fast_callback_no_options_plain),
                    Int64Representation::BigInt,
                );
            ADD_ALL_NO_OPTIONS_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_no_options".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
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
            *ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC.p().m() = CFunction::make_2::<usize, _, Local<Value>, _>(
                Some(FastCApiObject::add_all_typed_array_fast_callback_plain_f64),
                Int64Representation::Number,
            );
            ADD_ALL_FLOAT64_TYPED_ARRAY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_float64_typed_array".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_typed_array_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_OVERLOADS.start().m() = [*ADD_ALL_SEQ_C_FUNC.p(), *ADD_ALL_NO_OPTIONS_C_FUNC.p()];
            ADD_ALL_OVERLOADS_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_overload".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::new_with_c_function_overloads(
                isolate,
                Some(FastCApiObject::add_all_sequence_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::to(&mut span::<CFunction>::with_first(ADD_ALL_OVERLOADS.p().cast(), 2)),
            )),
            NONE,
        );
        if ADD_ALL_32BIT_INT_8ARGS_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_8ARGS_C_FUNC.p().m() = CFunction::make::<
                unsafe fn(usize, i32, i32, i32, u32, u32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32,
                _,
                _,
                _,
            >(
                Some(FastCApiObject::add_all32_bit_int_fast_callback_8_args_plain),
                Int64Representation::Number,
            );
            ADD_ALL_32BIT_INT_8ARGS_C_FUNC_GUARD.end();
        }
        if ADD_ALL_32BIT_INT_6ARGS_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_6ARGS_C_FUNC.p().m() = CFunction::make::<
                unsafe fn(usize, i32, i32, i32, u32, u32, u32, *mut FastApiCallbackOptions) -> i32,
                _,
                _,
                _,
            >(
                Some(FastCApiObject::add_all32_bit_int_fast_callback_6_args_plain),
                Int64Representation::Number,
            );
            ADD_ALL_32BIT_INT_6ARGS_C_FUNC_GUARD.end();
        }
        if ADD_ALL_32BIT_INT_5ARGS_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_5ARGS_C_FUNC.p().m() = CFunction::make::<
                unsafe fn(usize, i32, i32, i32, u32, u32, *mut FastApiCallbackOptions) -> i32,
                Ptr<FastApiCallbackOptions>,
                _,
                _,
            >(
                Some(FastCApiObject::add_all32_bit_int_fast_callback_5_args_plain),
                Int64Representation::Number,
            );
            ADD_ALL_32BIT_INT_5ARGS_C_FUNC_GUARD.end();
        }
        if C_FUNCTION_OVERLOADS_GUARD.begin() {
            *C_FUNCTION_OVERLOADS.start().m() =
                [*ADD_ALL_32BIT_INT_6ARGS_C_FUNC.p(), *ADD_ALL_32BIT_INT_5ARGS_C_FUNC.p()];
            C_FUNCTION_OVERLOADS_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"overloaded_add_all_32bit_int".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::new_with_c_function_overloads(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::to(&mut span::<CFunction>::with_first(C_FUNCTION_OVERLOADS.p().cast(), 2)),
            )),
            NONE,
        );
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"overloaded_add_all_8args".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"overloaded_add_all_32bit_int_no_sig".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::new_with_c_function_overloads(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::to(&mut span::<CFunction>::with_first(C_FUNCTION_OVERLOADS.p().cast(), 2)),
            )),
            NONE,
        );
        if ADD_32BIT_INT_C_FUNC_GUARD.begin() {
            *ADD_32BIT_INT_C_FUNC.p().m() =
                CFunction::make::<unsafe fn(usize, i32, u32, *mut FastApiCallbackOptions) -> i32, i32, u32, _>(
                    Some(FastCApiObject::add32_bit_int_fast_callback_plain),
                    Int64Representation::Number,
                );
            ADD_32BIT_INT_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_32bit_int".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add32_bit_int_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ADD_ALL_ANNOTATE_C_FUNC.p().m() = CFunction::make::<
                unsafe fn(usize, i32, u32, isize, usize, *mut FastApiCallbackOptions) -> f64,
                _,
                _,
                _,
            >(
                Some(FastCApiObject::add_all_annotate_fast_callback_plain),
                Int64Representation::Number,
            );
            ADD_ALL_ANNOTATE_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_annotate_enforce_range".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all_annotate_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *ENFORCE_RANGE_COMPARE_I32_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_f64::<i32>(Some(FastCApiObject::enforce_range_compare_plain_i32)),
                )
                .arg(),
            )
            .build_f64();
            ENFORCE_RANGE_COMPARE_I32_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"enforce_range_compare_i32".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_plain_i32),
                Local::<Data>::from_local_value(Local::new()),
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
            *ENFORCE_RANGE_COMPARE_U32_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_f64::<u32>(Some(FastCApiObject::enforce_range_compare_plain_u32)),
                )
                .arg(),
            )
            .build_f64();
            ENFORCE_RANGE_COMPARE_U32_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"enforce_range_compare_u32".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_plain_u32),
                Local::<Data>::from_local_value(Local::new()),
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
            *ENFORCE_RANGE_COMPARE_I64_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_f64::<isize>(Some(FastCApiObject::enforce_range_compare_plain_isize)),
                )
                .arg(),
            )
            .build_f64();
            ENFORCE_RANGE_COMPARE_I64_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"enforce_range_compare_i64".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_plain_isize),
                Local::<Data>::from_local_value(Local::new()),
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
            *ENFORCE_RANGE_COMPARE_U64_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_f64::<usize>(Some(FastCApiObject::enforce_range_compare_plain_usize)),
                )
                .arg(),
            )
            .build_f64();
            ENFORCE_RANGE_COMPARE_U64_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"enforce_range_compare_u64".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::enforce_range_compare_slow_callback_plain_usize),
                Local::<Data>::from_local_value(Local::new()),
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
            *CLAMP_COMPARE_I32_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_bool::<i32>(Some(FastCApiObject::clamp_compare_plain_i32)),
                )
                .arg(),
            )
            .build();
            CLAMP_COMPARE_I32_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"clamp_compare_i32".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_plain_i32),
                Local::<Data>::from_local_value(Local::new()),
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
            *CLAMP_COMPARE_U32_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_bool::<u32>(Some(FastCApiObject::clamp_compare_plain_u32)),
                )
                .arg(),
            )
            .build();
            CLAMP_COMPARE_U32_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"clamp_compare_u32".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_plain_u32),
                Local::<Data>::from_local_value(Local::new()),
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
            *CLAMP_COMPARE_I64_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_bool::<isize>(Some(FastCApiObject::clamp_compare_plain_isize)),
                )
                .arg(),
            )
            .build();
            CLAMP_COMPARE_I64_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"clamp_compare_i64".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_plain_isize),
                Local::<Data>::from_local_value(Local::new()),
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
            *CLAMP_COMPARE_U64_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new())
                        .fn_bool::<usize>(Some(FastCApiObject::clamp_compare_plain_usize)),
                )
                .arg(),
            )
            .build();
            CLAMP_COMPARE_U64_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"clamp_compare_u64".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::clamp_compare_slow_callback_plain_usize),
                Local::<Data>::from_local_value(Local::new()),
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
            *CHECK_RESTRICTED_FLOAT32_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new()).fn_fast_api_callback_options::<(), f32, false>(Some(
                        FastCApiObject::check_restricted_float32_fast_callback_plain,
                    )),
                )
                .arg(),
            )
            .build_f32_number();
            CHECK_RESTRICTED_FLOAT32_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"check_restricted_float32".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::check_restricted_float32_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *CHECK_RESTRICTED_FLOAT64_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut CFunctionBuilder::new()).fn_fast_api_callback_options::<(), f64, false>(Some(
                        FastCApiObject::check_restricted_float64_fast_callback_plain,
                    )),
                )
                .arg(),
            )
            .build_f64_number();
            CHECK_RESTRICTED_FLOAT64_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"check_restricted_float64".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::check_restricted_float64_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *IS_VALID_API_OBJECT_C_FUNC.p().m() = CFunction::make::<
                unsafe fn(usize, usize, *mut FastApiCallbackOptions) -> bool,
                bool,
                Object,
                Local<Value>,
            >(
                Some(FastCApiObject::is_fast_c_api_object_fast_callback_plain),
                Int64Representation::Number,
            );
            IS_VALID_API_OBJECT_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"is_fast_c_api_object".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::is_fast_c_api_object_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *CALL_TO_NUMBER_C_FUNC.p().m() =
                CFunction::make::<unsafe fn(usize, usize, *mut FastApiCallbackOptions), (), Object, Local<Object>>(
                    Some(FastCApiObject::call_to_number_fast_callback_plain),
                    Int64Representation::Number,
                );
            CALL_TO_NUMBER_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"call_to_number".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::call_to_number_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *TEST_WASM_MEMORY_C_FUNC.p().m() =
                CFunction::make::<unsafe fn(usize, u32, *mut FastApiCallbackOptions) -> bool, bool, Object, u32>(
                    Some(FastCApiObject::test_wasm_memory_fast_callback_plain),
                    Int64Representation::Number,
                );
            TEST_WASM_MEMORY_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"test_wasm_memory".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::test_wasm_memory_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
                Local::new(),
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
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"assert_is_external".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::assert_is_external_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        if GET_POINTER_C_FUNC_GUARD.begin() {
            *GET_POINTER_C_FUNC.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                    Ptr<rt::c_void>,
                    Object,
                    Ptr<FastApiCallbackOptions>,
                >(Some(FastCApiObject::get_pointer_fast_callback_plain), Int64Representation::Number);
            GET_POINTER_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"get_pointer".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::get_pointer_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *GET_NULL_POINTER_C_FUNC.p().m() = CFunction::make::<
                unsafe fn(usize, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                Ptr<rt::c_void>,
                Object,
                Ptr<FastApiCallbackOptions>,
            >(
                Some(FastCApiObject::get_null_pointer_fast_callback_plain),
                Int64Representation::Number,
            );
            GET_NULL_POINTER_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"get_null_pointer".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::get_null_pointer_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *PASS_POINTER_C_FUNC.p().m() =
                CFunction::make::<
                    unsafe fn(usize, *mut rt::c_void, *mut FastApiCallbackOptions) -> *mut rt::c_void,
                    Ptr<rt::c_void>,
                    Object,
                    Ptr<rt::c_void>,
                >(Some(FastCApiObject::pass_pointer_fast_callback_plain), Int64Representation::Number);
            PASS_POINTER_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"pass_pointer".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::pass_pointer_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *COMPARE_POINTERS_C_FUNC.p().m() = CFunction::make::<
                unsafe fn(usize, *mut rt::c_void, *mut rt::c_void, *mut FastApiCallbackOptions) -> bool,
                Ptr<rt::c_void>,
                Ptr<rt::c_void>,
                _,
            >(
                Some(FastCApiObject::compare_pointers_fast_callback_plain),
                Int64Representation::Number,
            );
            COMPARE_POINTERS_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"compare_pointers".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::compare_pointers_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *SUM_INT64_AS_NUMBER_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(
                    usize,
                    isize,
                    isize,
                    *mut FastApiCallbackOptions,
                ) -> isize, CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize>(
                    Some(FastCApiObject::sum_int64_fast_callback_plain),
                ),
            )
            .build_isize_number();
            SUM_INT64_AS_NUMBER_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"sum_int64_as_number".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_int64_as_number_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *SUM_INT64_AS_BIGINT_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(
                    usize,
                    isize,
                    isize,
                    *mut FastApiCallbackOptions,
                ) -> isize, CFunctionBuilderWithFunctionIsizeCTypeInfoBuilderIsize>(
                    Some(FastCApiObject::sum_int64_fast_callback_plain),
                ),
            )
            .build_isize_bigint();
            SUM_INT64_AS_BIGINT_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"sum_int64_as_bigint".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_int64_as_bigint_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *SUM_UINT64_AS_NUMBER_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(
                    usize,
                    usize,
                    usize,
                    *mut FastApiCallbackOptions,
                ) -> usize, CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize>(
                    Some(FastCApiObject::sum_uint64_fast_callback_plain),
                ),
            )
            .build_usize_number();
            SUM_UINT64_AS_NUMBER_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"sum_uint64_as_number".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_uint64_as_number_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
            *SUM_UINT64_AS_BIGINT_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(&mut CFunctionBuilder::new()).fn_::<unsafe fn(
                    usize,
                    usize,
                    usize,
                    *mut FastApiCallbackOptions,
                ) -> usize, CFunctionBuilderWithFunctionUsizeCTypeInfoBuilderUsize>(
                    Some(FastCApiObject::sum_uint64_fast_callback_plain),
                ),
            )
            .build_usize_bigint();
            SUM_UINT64_AS_BIGINT_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"sum_uint64_as_bigint".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::sum_uint64_as_bigint_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"fast_call_count".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::fast_call_count_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"slow_call_count".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::slow_call_count_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasNoSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"reset_counts".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::reset_counts_plain),
                Local::<Data>::from_local_value(Local::new()),
                signature,
                1,
                ConstructorBehavior::Throw,
                SideEffectType::HasSideEffect,
                Ptr::null(),
                0,
                0,
                0,
            )),
            NONE,
        );
        // V8_USE_SIMULATOR_WITH_GENERIC_C_CALLS
        if ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC_GUARD.begin() {
            *ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC.p().m() = Ptr::to(
                &mut Ptr::to(
                    &mut Ptr::to(&mut Ptr::to(&mut CFunctionBuilder::new()).fn_i32_fast_api_callback_options(Some(
                        FastCApiObject::add_all32_bit_int_fast_callback_5_args_plain,
                    )))
                    .arg::<CTypeInfoBuilder<u32>>(),
                )
                .arg::<CTypeInfoBuilderNone<u32, { c_type_info_flags::ENFORCE_RANGE_BIT }>>(),
            )
            .build_none();
            ADD_ALL_32BIT_INT_5ARGS_ENFORCE_RANGE_C_FUNC_GUARD.end();
        }
        api_obj_ctor.prototype_template().set_isolate(
            isolate,
            c"add_all_5args_enforce_range".p(),
            Local::<Data>::from_local_function_template(FunctionTemplate::make(
                isolate,
                Some(FastCApiObject::add_all32_bit_int_slow_callback_plain),
                Local::<Data>::from_local_value(Local::new()),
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
        api_obj_ctor.instance_template().set_internal_field_count(FastCApiObject::V8_WRAPPER_OBJECT_INDEX + 1);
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

pub unsafe fn create_leaf_interface_object(info: Ptr<FunctionCallbackInfo<Value>>) {
    if !info.is_construct_call() {
        info.get_isolate()
            .throw_error::<55, 55>(Ptr::new(rt::literal(b"LeafInterfaceType helper must be constructed with new.\0")));
    }
}

pub unsafe fn create_leaf_interface_object_plain(p0: *const FunctionCallbackInfo<Value>) {
    create_leaf_interface_object(Ptr::new(p0))
}

impl Shell {
    pub unsafe fn create_leaf_interface_type_template(isolate: Ptr<Isolate>) -> Local<FunctionTemplate> {
        let leaf_object_ctor = FunctionTemplate::make(
            isolate,
            Some(create_leaf_interface_object_plain),
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        leaf_object_ctor.set_class_name(String::new_from_utf8_literal_with_type::<18, 18>(
            isolate,
            Ptr::new(rt::literal(b"LeafInterfaceType\0")),
            NewStringType::Normal,
        ));
        leaf_object_ctor
    }
}

pub unsafe fn d8_intercept_callback_plain(p0: usize, p1: *const PropertyCallbackInfo<Value>) -> u32 {
    d8_intercept_callback(rt::same_bytes(p0), Ptr::new(p1)) as u32
}

pub unsafe fn d8_intercept_callback(property: Local<Name>, info: Ptr<PropertyCallbackInfo<Value>>) -> Intercepted {
    let isolate = info.get_isolate();
    let data = info.data_v2::<{ PropertyCallbackInfo::<Value>::CALLBACK_INFO_INDEX }>().as_value();
    if !data.is_function() {
        isolate.throw_error::<40, 40>(Ptr::new(rt::literal(b"Interceptor callback must be a function\0")));
        return Intercepted::Yes;
    }
    let context = isolate.get_current_context();
    let fn_ = data.as_function();
    let mut argv: [Local<Value>; 1] = [Local::<Value>::from_local_name(property)];
    let mut ret_ = Local::<Value>::new();
    if fn_.call(context, Local::from_local_object(info.holder()), 1, argv.p().cast()).to_local(ret_.p()) {
        Ptr::to(&mut info.get_return_value()).set_local(ret_);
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

pub unsafe fn parse_access_policy(isolate: Ptr<Isolate>, val: Local<Value>, policy: Ptr<AccessPolicy>) -> bool {
    if val.is_boolean() {
        *policy.m() = if val.boolean_value(isolate) { AccessPolicy::Allow } else { AccessPolicy::Deny };
        return true;
    }
    if val.is_string() {
        rt::object!(str_ = Utf8Value::construct(isolate, val));
        if strcmp((*str_).deref_mut().raw(), c"same-context".as_ptr()) == 0 {
            *policy.m() = AccessPolicy::SameContext;
            return true;
        }
        if strcmp((*str_).deref_mut().raw(), c"security-token".as_ptr()) == 0 {
            *policy.m() = AccessPolicy::SecurityToken;
            return true;
        }
    }
    isolate.throw_error::<81, 81>(Ptr::new(rt::literal(
        b"Invalid access policy: expected true, false, \"same-context\", or \"security-token\"\0",
    )));
    false
}

pub unsafe fn d8_access_check(
    accessing_context: Local<Context>,
    accessed_object: Local<Object>,
    data: Local<Value>,
) -> bool {
    if accessed_object.internal_field_count() == 0 {
        return true;
    }
    let policy = AccessPolicy::from_raw(
        accessed_object.get_aligned_pointer_from_internal_field(0, EMBEDDER_DATA_TYPE_TAG_DEFAULT).raw() as usize,
    );
    match policy {
        AccessPolicy::Allow => true,
        AccessPolicy::Deny => false,
        AccessPolicy::SameContext => {
            let isolate = Isolate::get_current();
            let mut creation_context = Local::<Context>::new();
            if accessed_object.get_creation_context_with_isolate(isolate).to_local(creation_context.p()) {
                return accessing_context.eq(creation_context.p());
            }
            false
        }
        AccessPolicy::SecurityToken => {
            let isolate = Isolate::get_current();
            let mut creation_context = Local::<Context>::new();
            if accessed_object.get_creation_context_with_isolate(isolate).to_local(creation_context.p()) {
                return accessing_context.get_security_token().strict_equals(creation_context.get_security_token());
            }
            false
        }
    }
}

pub unsafe fn d8_access_check_plain(p0: usize, p1: usize, p2: usize) -> bool {
    d8_access_check(rt::same_bytes(p0), rt::same_bytes(p1), rt::same_bytes(p2))
}

impl Shell {
    pub unsafe fn create_interceptor_object(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if info.length() == 0 || !info.index(0).is_function() {
            isolate.throw_error::<49, 49>(Ptr::new(rt::literal(b"Usage: d8.test.createInterceptorObject(function)\0")));
            return;
        }
        let context = isolate.get_current_context();
        let ctor = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let templ = ctor.instance_template();
        templ.set_handler(Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
            Some(d8_intercept_callback_plain),
            None,
            None,
            None,
            None,
            Local::<Data>::from_local_value(info.index(0)),
            property_handler_flags::NONE,
        )));
        let mut fn_ = Local::<Function>::new();
        if !ctor.get_function(context).to_local(fn_.p()) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !fn_.new_instance(context).to_local(instance.p()) {
            return;
        }
        Ptr::to(&mut info.get_return_value()).set_local(instance);
    }

    pub unsafe fn create_access_checked_object(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if info.length() == 0 {
            isolate.throw_error::<49, 49>(Ptr::new(rt::literal(b"Usage: d8.test.createAccessCheckedObject(policy)\0")));
            return;
        }
        let mut policy = AccessPolicy::Deny;
        if !parse_access_policy(isolate, info.index(0), policy.p()) {
            return;
        }
        let context = isolate.get_current_context();
        let ctor = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let templ = ctor.instance_template();
        templ.set_internal_field_count(1);
        templ.set_access_check_callback(Some(d8_access_check_plain), Local::new());
        let mut fn_ = Local::<Function>::new();
        if !ctor.get_function(context).to_local(fn_.p()) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !fn_.new_instance(context).to_local(instance.p()) {
            return;
        }
        instance.set_aligned_pointer_in_internal_field(
            0,
            Ptr::new(policy as usize as *mut rt::c_void),
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        Ptr::to(&mut info.get_return_value()).set_local(instance);
    }

    pub unsafe fn create_access_checked_interceptor_object(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if info.length() < 2 || !info.index(1).is_function() {
            isolate.throw_error::<70, 70>(Ptr::new(rt::literal(
                b"Usage: d8.test.createAccessCheckedInterceptorObject(policy, function)\0",
            )));
            return;
        }
        let mut policy = AccessPolicy::Deny;
        if !parse_access_policy(isolate, info.index(0), policy.p()) {
            return;
        }
        let context = isolate.get_current_context();
        let ctor = FunctionTemplate::make(
            isolate,
            None,
            Local::new(),
            Local::new(),
            0,
            ConstructorBehavior::Allow,
            SideEffectType::HasSideEffect,
            Ptr::null(),
            0,
            0,
            0,
        );
        let templ = ctor.instance_template();
        templ.set_internal_field_count(1);
        templ.set_access_check_callback_and_handler(
            Some(d8_access_check_plain),
            Ptr::to(&mut NamedPropertyHandlerConfiguration::new(
                Some(d8_intercept_callback_plain),
                None,
                None,
                None,
                None,
                Local::<Data>::from_local_value(info.index(1)),
                property_handler_flags::NONE,
            )),
            Ptr::to(&mut IndexedPropertyHandlerConfiguration::new(
                None,
                None,
                None,
                None,
                None,
                Local::new(),
                property_handler_flags::NONE,
            )),
            Local::new(),
        );
        let mut fn_ = Local::<Function>::new();
        if !ctor.get_function(context).to_local(fn_.p()) {
            return;
        }
        let mut instance = Local::<Object>::new();
        if !fn_.new_instance(context).to_local(instance.p()) {
            return;
        }
        instance.set_aligned_pointer_in_internal_field(
            0,
            Ptr::new(policy as usize as *mut rt::c_void),
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
        Ptr::to(&mut info.get_return_value()).set_local(instance);
    }

    pub unsafe fn set_access_policy(info: Ptr<FunctionCallbackInfo<Value>>) {
        let isolate = info.get_isolate();
        if info.length() < 2 || !info.index(0).is_object() {
            isolate.throw_error::<47, 47>(Ptr::new(rt::literal(b"Usage: d8.test.setAccessPolicy(object, policy)\0")));
            return;
        }
        let obj = info.index(0).as_();
        if obj.internal_field_count() == 0 {
            isolate.throw_error::<38, 38>(Ptr::new(rt::literal(b"Object does not support access checks\0")));
            return;
        }
        let mut policy = AccessPolicy::Deny;
        if !parse_access_policy(isolate, info.index(1), policy.p()) {
            return;
        }
        obj.set_aligned_pointer_in_internal_field(
            0,
            Ptr::new(policy as usize as *mut rt::c_void),
            EMBEDDER_DATA_TYPE_TAG_DEFAULT,
        );
    }
}
