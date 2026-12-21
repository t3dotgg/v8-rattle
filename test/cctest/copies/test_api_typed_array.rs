// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-typed-array.cc

use crate::include::v8_object;
use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::Integer;
use crate::include::v8_typed_array::TypedArray;
use crate::lib::array::array;
use crate::lib::math::isnan_f64;
use crate::lib::span::span;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq};
use crate::src::base::strings::snprintf;
use crate::src::common::globals::{
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY,
    EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType,
};
use crate::src::execution::isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::objects::Object;
use crate::src::objects::union::Number;
use crate::test_::cctest::cctest::{CcTest, compile_run_str, v8_str};
use crate::test_::cctest::heap::heap_utils::invoke_major_gc;
use crate::test_::cctest::test_api_typed_array::check_element_value;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn object_with_external_array_test_helper_f64(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<f64>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i as f64;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_f32(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<f32>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i as f32;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i32(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<i32>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i16(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<i16>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i as i16;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i8(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<i8>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i as i8;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u8(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<u8>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i as u8;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u32(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<u32>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i as u32;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u16(
    v8_isolate: Ptr<Isolate>,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(obj.deref());
    let isolate = v8_isolate.cast::<isolate::Isolate>();
    Ptr::to(&mut obj.set(
        context,
        Local::from_local(v8_str(c"field".p())),
        Local::from_local_integer(Integer::make(v8_isolate, 1503)),
    ))
    .from_just_move();
    check!(
        Ptr::to(&mut context.global().set(
            context,
            Local::from_local(v8_str(c"ext_array".p())),
            Local::from_local_typed_array(obj)
        ))
        .from_just_move(),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".p());
    check_eq!(
        1503,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".p());
    check_eq!(
        1,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".p(),
    );
    check_eq!(
        -28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".p());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".p();
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        low,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"low == result->IntegerValue(context).FromJust()"
    );
    snprintf(span::from_array_mut(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(test_buf.data_mut());
    check_eq!(
        high,
        Ptr::to(&mut result.integer_value(context)).from_just_move(),
        c"high == result->IntegerValue(context).FromJust()"
    );
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".p());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    snprintf(
        span::from_array_mut(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .p(),
        rt::va!(element_count),
    );
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Make sure out-of-range stores do not throw.
    snprintf(span::from_array_mut(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".p(), rt::va!(element_count));
    result = compile_run_str(test_buf.data_mut());
    check!(!result.boolean_value(v8_isolate), c"!result->BooleanValue(v8_isolate)");
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked_2().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<Number, Object, _, _>(Object::get_element(isolate, DirectHandle::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked_2().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".p());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, expected_value, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".p());
        check_eq!(
            0,
            Ptr::to(&mut result.int32_value(context)).from_just_move(),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".p();
        let signed_data = c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".p();
        let pixel_data = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".p();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        snprintf(span::from_array_mut(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".p(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(test_buf.data_mut());
        check!(result.boolean_value(v8_isolate), c"result->BooleanValue(v8_isolate)");
    }
    let data_ptr = jsobj.data_ptr().cast::<u16>();
    for i in 0..element_count {
        *data_ptr.offset(i as isize).m() = i as u16;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_value();
    V8_FLAGS.allow_natives_syntax.set(true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".p());
    check_eq!(
        4800,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    V8_FLAGS.allow_natives_syntax.set(old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".p());
    check_eq!(
        33,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".p());
    check_eq!(
        12,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".p());
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);".p(),
    );
    check_eq!(77, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"0".p())))).to_local_checked().int32_value(context)).from_just_move(), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Ptr::to(&mut Ptr::to(&mut v8_object::Object::cast(result.deref()).get(context, Local::from_local(v8_str(c"1".p())))).to_local_checked().int32_value(context)).from_just_move(), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".p());
    check_eq!(
        23,
        Ptr::to(&mut result.int32_value(context)).from_just_move(),
        c"23 == result->Int32Value(context).FromJust()"
    );
}
