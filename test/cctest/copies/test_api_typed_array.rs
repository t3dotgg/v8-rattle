// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-typed-array.cc

use crate::include::v8_context::Context;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::include::v8_primitive::Integer;
use crate::include::v8_typed_array::TypedArray;
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::math::isnan_f64;
use crate::lib::span::span;
use crate::src::api::api::Utils;
use crate::src::base::logging::{check, check_eq, v8_fatal};
use crate::src::base::strings::sn_print_f;
use crate::src::common::globals::{
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY,
    EXTERNAL_UINT8_CLAMPED_ARRAY, ExternalArrayType,
};
use crate::src::copies::base::logging::cmp_eq_impl_isize;
use crate::src::execution::isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::objects;
use crate::src::objects::casting::cast;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::union::{JSAny, Number};
use crate::test_::cctest::cctest::{CcTest, compile_run_str, v8_str};
use crate::test_::cctest::heap::heap_utils::invoke_major_gc;
use crate::test_::cctest::test_api_typed_array::check_element_value;

pub unsafe fn object_with_external_array_test_helper_f64(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut f64;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as f64;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_f32(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut f32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as f32;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i32(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut i32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i16(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut i16;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as i16;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i8(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut i8;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as i8;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u8(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut u8;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u8;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u32(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut u32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u32;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u16(
    v8_isolate: *mut Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut isolate::Isolate;
    Maybe::<bool>::from_just_move(&mut Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        low,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    let _cmp = cmp_eq_impl_isize(
        high,
        Maybe::<isize>::from_just_move(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 7);
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(objects::Object::number_value(cast::<TaggedObject, TaggedUnion<Number, TaggedObject>, Number, objects::Object>(objects::Object::get_element(isolate, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(isolate, 0, DirectHandle::<JSAny>::from_direct_handle_js_typed_array(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data_mut(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut u16;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u16;
    }
    let old_natives_flag_sentry = V8_FLAGS.allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut Object::get(Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}
