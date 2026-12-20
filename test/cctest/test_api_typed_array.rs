// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-typed-array.cc

use crate::include::{v8_isolate, v8_object, v8_typed_array};
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, ArrayBufferView, BackingStore, BackingStoreInitializationMode, DataView,
    SharedArrayBuffer,
};
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal, New_2, New_3};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::EMBEDDER_DATA_TYPE_TAG_DEFAULT;
use crate::include::v8_primitive::Integer;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, TypedArray, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::math::isnan_f64;
use crate::lib::span::span;
use crate::src::api::api::{Make, Make_3, OpenDirectHandle_2, Utils};
use crate::src::base::logging::{
    check, check_eq, check_eq_3, cmp_eq_impl_i32_usize, cmp_eq_impl_usize, cmp_eq_impl_void, v8_fatal,
};
use crate::src::base::strings::sn_print_f;
use crate::src::common::globals::{
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY,
    ExternalArrayType,
};
use crate::src::copies::base::logging::cmp_eq_impl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, V8_FLAGS};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{TaggedNumber, TaggedObject};
use crate::src::objects::union::{Union, UnionHeapNumberBigInt};
use crate::test_::cctest::cctest::{CcTest, LocalContext, RegisterThreadedTest, compile_run_str, v8_str};
use crate::test_::cctest::heap::heap_utils::invoke_major_gc;
use crate::test_::cctest::test_api::check_internal_fields_are_zero;

pub unsafe fn check_element_value(
    isolate: *mut Isolate,
    expected: i32,
    obj: DirectHandle<UnionHeapNumberBigInt>,
    offset: i32,
) {
    let element = Object::get_element(isolate, obj, offset as u32).to_handle_checked().deref_object();
    check_eq!(expected, Smi::to_int(element), c"expected == i::Smi::ToInt(element)");
}

pub unsafe fn object_with_external_array_test_helper_f64(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut f64;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as f64;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_f32(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut f32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as f32;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i32(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut i32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i16(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut i16;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as i16;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_i8(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut i8;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as i8;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u8(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut u8;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u8;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u32(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut u32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u32;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn object_with_external_array_test_helper_u16(
    v8_isolate: *mut v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const obj));
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
        Local::<TypedArray>::arrow(&raw const obj) as *mut v8_object::Object,
        context,
        Local::<Value>::from_local(v8_str(c"field".as_ptr())),
        Local::<Value>::from_local_integer(Integer::make(v8_isolate, 1503)),
    ));
    check!(
        Maybe::<bool>::from_just_mut(&mut v8_object::Object::set(
            Local::<v8_object::Object>::arrow(&Context::global(Local::<Context>::arrow(&raw const context))),
            context,
            Local::<Value>::from_local(v8_str(c"ext_array".as_ptr())),
            Local::<Value>::from_local_typed_array(obj)
        )),
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = compile_run_str(c"ext_array.field".as_ptr());
    check_eq!(
        1503,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1503 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[1]".as_ptr());
    check_eq!(
        1,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"1 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned smis
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned smis in reverse order
    result = compile_run_str(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check pass through of assigned HeapNumbers
    result = compile_run_str(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    check_eq!(
        -28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"-28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers
    result = compile_run_str(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Check assigned HeapNumbers in reverse order
    result = compile_run_str(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    rt::local!(test_buf, array<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(low));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        low,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"low == result->IntegerValue(context).FromJust()");
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), boundary_program, rt::va!(high));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    let _cmp = cmp_eq_impl_isize_isize(
        high,
        Maybe::<isize>::from_just_mut(&mut Value::integer_value(Local::<Value>::arrow(&raw const result), context)),
    );
    rt::check!(_cmp, v8_fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = compile_run_str(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    invoke_major_gc(CcTest::heap());
    check_eq!(
        28,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"28 == result->Int32Value(context).FromJust()"
    );
    // Make sure out-of-range loads do not throw.
    sn_print_f(
        <span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = compile_run_str(array::<i8, 1024>::data(test_buf));
    check!(
        !Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"0 == result->Int32Value(context).FromJust()"
    );
    if array_type == EXTERNAL_FLOAT64_ARRAY || array_type == EXTERNAL_FLOAT32_ARRAY {
        check!(isnan_f64(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 7).to_handle_checked().deref_object()))), c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            7,
        );
    }
    result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"2 == result->Int32Value(context).FromJust()"
    );
    check_eq!(2, rt::f64_to_i32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(Object::get_element(isolate, DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj), 6).to_handle_checked().deref_object()))), c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != EXTERNAL_FLOAT32_ARRAY && array_type != EXTERNAL_FLOAT64_ARRAY {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == EXTERNAL_UINT8_CLAMPED_ARRAY { 255 } else { 0 };
        check_eq!(
            expected_value,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"expected_value == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            expected_value,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        result = compile_run_str(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        check_eq!(
            0,
            Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
            c"0 == result->Int32Value(context).FromJust()"
        );
        check_element_value(
            isolate,
            0,
            DirectHandle::<UnionHeapNumberBigInt>::from_direct_handle_js_typed_array(jsobj),
            5,
        );
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == EXTERNAL_UINT8_ARRAY
            || array_type == EXTERNAL_UINT16_ARRAY
            || array_type == EXTERNAL_UINT32_ARRAY;
        let is_pixel_data = array_type == EXTERNAL_UINT8_CLAMPED_ARRAY;
        sn_print_f(<span<i8>>::from_array::<array<i8, 1024>, 1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = compile_run_str(array::<i8, 1024>::data(test_buf));
        check!(
            Value::boolean_value(Local::<Value>::arrow(&raw const result), v8_isolate),
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::data_ptr(jsobj.arrow().arrow().arrow()) as *mut u16;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u16;
    }
    let old_natives_flag_sentry = (*V8_FLAGS.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = compile_run_str(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    // Test count operations
    result = compile_run_str(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    check_eq!(
        4800,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"4800 == result->Int32Value(context).FromJust()"
    );
    FlagValue::<bool>::set(&raw mut (*V8_FLAGS.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = compile_run_str(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    check_eq!(
        33,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"33 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    check_eq!(
        12,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"12 == result->Int32Value(context).FromJust()"
    );
    result = compile_run_str(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    check_eq!(77, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"0".as_ptr()))))), context)), c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    check_eq!(23, Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&MaybeLocal::<Value>::to_local_checked(&mut v8_object::Object::get(v8_object::Object::cast(Local::<Value>::deref(&raw const result)), context, Local::<Value>::from_local(v8_str(c"1".as_ptr()))))), context)), c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = compile_run_str(c"ext_array[1] = 23;".as_ptr());
    check_eq!(
        23,
        Maybe::<i32>::from_just_mut(&mut Value::int32_value(Local::<Value>::arrow(&raw const result), context)),
        c"23 == result->Int32Value(context).FromJust()"
    );
}

pub unsafe fn typed_array_test_helper_f64<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<f64>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Float64Array::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<f64>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float64_array(ta),
    );
    check_eq!(
        element_count,
        TypedArray::length(Local::<Float64Array>::arrow(&raw const ta) as *mut TypedArray) as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<f64>(),
        ArrayBufferView::byte_offset(Local::<Float64Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<f64>(),
        ArrayBufferView::byte_length(Local::<Float64Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<Float64Array>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(Local::<
        Float64Array,
    >::arrow(
        &raw const ta
    )
        as *mut ArrayBufferView))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<Float64Array>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut f64)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i as f64;
    }
    object_with_external_array_test_helper_f64(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::from_local_float64_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_float64_array(Local::<Float64Array>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn typed_array_test_helper_f32<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<f32>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Float32Array::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<f32>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float32_array(ta),
    );
    check_eq!(
        element_count,
        TypedArray::length(Local::<Float32Array>::arrow(&raw const ta) as *mut TypedArray) as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<f32>(),
        ArrayBufferView::byte_offset(Local::<Float32Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<f32>(),
        ArrayBufferView::byte_length(Local::<Float32Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<Float32Array>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(Local::<
        Float32Array,
    >::arrow(
        &raw const ta
    )
        as *mut ArrayBufferView))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<Float32Array>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut f32)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i as f32;
    }
    object_with_external_array_test_helper_f32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::from_local_float32_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_float32_array(Local::<Float32Array>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn typed_array_test_helper_i32<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<i32>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Int32Array::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<i32>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int32_array(ta),
    );
    check_eq!(
        element_count,
        TypedArray::length(Local::<Int32Array>::arrow(&raw const ta) as *mut TypedArray) as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<i32>(),
        ArrayBufferView::byte_offset(Local::<Int32Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<i32>(),
        ArrayBufferView::byte_length(Local::<Int32Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<Int32Array>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
        Local::<Int32Array>::arrow(&raw const ta) as *mut ArrayBufferView
    ))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<Int32Array>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut i32)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i;
    }
    object_with_external_array_test_helper_i32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::from_local_int32_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_int32_array(Local::<Int32Array>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn typed_array_test_helper_i16<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<i16>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Int16Array::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<i16>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int16_array(ta),
    );
    check_eq!(
        element_count,
        TypedArray::length(Local::<Int16Array>::arrow(&raw const ta) as *mut TypedArray) as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<i16>(),
        ArrayBufferView::byte_offset(Local::<Int16Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<i16>(),
        ArrayBufferView::byte_length(Local::<Int16Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<Int16Array>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
        Local::<Int16Array>::arrow(&raw const ta) as *mut ArrayBufferView
    ))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<Int16Array>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut i16)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i as i16;
    }
    object_with_external_array_test_helper_i16(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::from_local_int16_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_int16_array(Local::<Int16Array>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn typed_array_test_helper_i8<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<i8>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Int8Array::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<i8>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(Local::<
        ArrayBufferView,
    >::from_local_int8_array(
        ta
    ));
    check_eq!(
        element_count,
        TypedArray::length(Local::<Int8Array>::arrow(&raw const ta) as *mut TypedArray) as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<i8>(),
        ArrayBufferView::byte_offset(Local::<Int8Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<i8>(),
        ArrayBufferView::byte_length(Local::<Int8Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<Int8Array>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
        Local::<Int8Array>::arrow(&raw const ta) as *mut ArrayBufferView
    ))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<Int8Array>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut i8)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i as i8;
    }
    object_with_external_array_test_helper_i8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::from_local_int8_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_int8_array(Local::<Int8Array>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn typed_array_test_helper<ArrayBufferType: Copy, TypedArray: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    TypedArray: Make_3,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
    Local<ArrayBufferView>: New_3<TypedArray>,
    Local<v8_typed_array::TypedArray>: New_3<TypedArray>,
    Utils: OpenDirectHandle_2<TypedArray>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<u8>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = <TypedArray as Make_3>::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<u8>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(<Local<
        ArrayBufferView,
    > as New_3<TypedArray>>::new(
        ta
    ));
    check_eq!(
        element_count,
        v8_typed_array::TypedArray::length(Local::<TypedArray>::arrow(&raw const ta) as *mut v8_typed_array::TypedArray)
            as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<u8>(),
        ArrayBufferView::byte_offset(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<u8>(),
        ArrayBufferView::byte_length(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<TypedArray>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
        Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView
    ))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut u8)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i as u8;
    }
    object_with_external_array_test_helper_u8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        <Local<v8_typed_array::TypedArray> as New_3<TypedArray>>::new(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = <Utils as OpenDirectHandle_2<TypedArray>>::open_direct_handle(Local::<TypedArray>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn typed_array_test_helper_u32<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<u32>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Uint32Array::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<u32>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint32_array(ta),
    );
    check_eq!(
        element_count,
        TypedArray::length(Local::<Uint32Array>::arrow(&raw const ta) as *mut TypedArray) as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<u32>(),
        ArrayBufferView::byte_offset(Local::<Uint32Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<u32>(),
        ArrayBufferView::byte_length(Local::<Uint32Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<Uint32Array>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
        Local::<Uint32Array>::arrow(&raw const ta) as *mut ArrayBufferView
    ))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<Uint32Array>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut u32)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i as u32;
    }
    object_with_external_array_test_helper_u32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::from_local_uint32_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_uint32_array(Local::<Uint32Array>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn typed_array_test_helper_u16<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New_2<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        (element_count + 2) as usize * size_of::<u16>(),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Uint16Array::make(
        <Local<ArrayBufferBase> as New_2<ArrayBufferType>>::new(ab),
        2 * size_of::<u16>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint16_array(ta),
    );
    check_eq!(
        element_count,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const ta) as *mut TypedArray) as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq_3!(
        2 * size_of::<u16>(),
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq_3!(
        element_count as usize * size_of::<u16>(),
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const ta) as *mut ArrayBufferView),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<Uint16Array>::arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    check_eq!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&ArrayBufferView::get_buffer(
        Local::<Uint16Array>::arrow(&raw const ta) as *mut ArrayBufferView
    ))));
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<Uint16Array>::arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::data(
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBufferType>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .arrow(),
    ) as *mut u16)
        .add(2);
    for i in 0..element_count {
        *data.offset(i as isize) = i as u16;
    }
    object_with_external_array_test_helper_u16(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::from_local_uint16_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_uint16_array(Local::<Uint16Array>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn test_uint8_array() {
    typed_array_test_helper::<ArrayBuffer, Uint8Array, false>(EXTERNAL_UINT8_ARRAY, 0, 0xFF);
}

pub static REGISTER_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_uint8_array() {
    RegisterThreadedTest::construct(REGISTER_UINT8_ARRAY.p(), Some(test_uint8_array), c"Uint8Array".as_ptr());
}

pub static REGISTER_TEST_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_uint8_array() {
    CcTest::construct(
        REGISTER_TEST_UINT8_ARRAY.p(),
        Some(test_uint8_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT8_ARRAY.p());
}

pub unsafe fn test_int8_array() { typed_array_test_helper_i8::<ArrayBuffer, false>(EXTERNAL_INT8_ARRAY, -0x80, 0x7F); }

pub static REGISTER_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_int8_array() {
    RegisterThreadedTest::construct(REGISTER_INT8_ARRAY.p(), Some(test_int8_array), c"Int8Array".as_ptr());
}

pub static REGISTER_TEST_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_int8_array() {
    CcTest::construct(
        REGISTER_TEST_INT8_ARRAY.p(),
        Some(test_int8_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Int8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT8_ARRAY.p());
}

pub unsafe fn test_uint16_array() {
    typed_array_test_helper_u16::<ArrayBuffer, false>(EXTERNAL_UINT16_ARRAY, 0, 0xFFFF);
}

pub static REGISTER_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_uint16_array() {
    RegisterThreadedTest::construct(REGISTER_UINT16_ARRAY.p(), Some(test_uint16_array), c"Uint16Array".as_ptr());
}

pub static REGISTER_TEST_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_uint16_array() {
    CcTest::construct(
        REGISTER_TEST_UINT16_ARRAY.p(),
        Some(test_uint16_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT16_ARRAY.p());
}

pub unsafe fn test_int16_array() {
    typed_array_test_helper_i16::<ArrayBuffer, false>(EXTERNAL_INT16_ARRAY, -0x8000, 0x7FFF);
}

pub static REGISTER_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_int16_array() {
    RegisterThreadedTest::construct(REGISTER_INT16_ARRAY.p(), Some(test_int16_array), c"Int16Array".as_ptr());
}

pub static REGISTER_TEST_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_int16_array() {
    CcTest::construct(
        REGISTER_TEST_INT16_ARRAY.p(),
        Some(test_int16_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Int16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT16_ARRAY.p());
}

pub unsafe fn test_uint32_array() {
    typed_array_test_helper_u32::<ArrayBuffer, false>(EXTERNAL_UINT32_ARRAY, 0, (2147483647u32 * 2 + 1) as isize);
}

pub static REGISTER_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_uint32_array() {
    RegisterThreadedTest::construct(REGISTER_UINT32_ARRAY.p(), Some(test_uint32_array), c"Uint32Array".as_ptr());
}

pub static REGISTER_TEST_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_uint32_array() {
    CcTest::construct(
        REGISTER_TEST_UINT32_ARRAY.p(),
        Some(test_uint32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT32_ARRAY.p());
}

pub unsafe fn test_int32_array() {
    typed_array_test_helper_i32::<ArrayBuffer, false>(EXTERNAL_INT32_ARRAY, (-2147483647i32 - 1) as isize, 2147483647);
}

pub static REGISTER_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_int32_array() {
    RegisterThreadedTest::construct(REGISTER_INT32_ARRAY.p(), Some(test_int32_array), c"Int32Array".as_ptr());
}

pub static REGISTER_TEST_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_int32_array() {
    CcTest::construct(
        REGISTER_TEST_INT32_ARRAY.p(),
        Some(test_int32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Int32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT32_ARRAY.p());
}

pub unsafe fn test_float32_array() {
    typed_array_test_helper_f32::<ArrayBuffer, false>(EXTERNAL_FLOAT32_ARRAY, -500, 500);
}

pub static REGISTER_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_float32_array() {
    RegisterThreadedTest::construct(REGISTER_FLOAT32_ARRAY.p(), Some(test_float32_array), c"Float32Array".as_ptr());
}

pub static REGISTER_TEST_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_float32_array() {
    CcTest::construct(
        REGISTER_TEST_FLOAT32_ARRAY.p(),
        Some(test_float32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Float32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FLOAT32_ARRAY.p());
}

pub unsafe fn test_float64_array() {
    typed_array_test_helper_f64::<ArrayBuffer, false>(EXTERNAL_FLOAT64_ARRAY, -500, 500);
}

pub static REGISTER_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_float64_array() {
    RegisterThreadedTest::construct(REGISTER_FLOAT64_ARRAY.p(), Some(test_float64_array), c"Float64Array".as_ptr());
}

pub static REGISTER_TEST_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_float64_array() {
    CcTest::construct(
        REGISTER_TEST_FLOAT64_ARRAY.p(),
        Some(test_float64_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Float64Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FLOAT64_ARRAY.p());
}

pub unsafe fn test_uint8_clamped_array() {
    typed_array_test_helper::<ArrayBuffer, Uint8ClampedArray, false>(EXTERNAL_UINT8_CLAMPED_ARRAY, 0, 0xFF);
}

pub static REGISTER_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_uint8_clamped_array() {
    RegisterThreadedTest::construct(
        REGISTER_UINT8_CLAMPED_ARRAY.p(),
        Some(test_uint8_clamped_array),
        c"Uint8ClampedArray".as_ptr(),
    );
}

pub static REGISTER_TEST_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_uint8_clamped_array() {
    CcTest::construct(
        REGISTER_TEST_UINT8_CLAMPED_ARRAY.p(),
        Some(test_uint8_clamped_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint8ClampedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT8_CLAMPED_ARRAY.p());
}

pub unsafe fn test_data_view() {
    let size: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, (2 + size) as usize, BackingStoreInitializationMode::ZeroInitialized);
    let dv = DataView::make(Local::<ArrayBufferBase>::from_local_array_buffer(ab), 2, size as usize);
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(Local::<
        ArrayBufferView,
    >::from_local_data_view(
        dv
    ));
    let _cmp = cmp_eq_impl_usize(
        2,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2u == dv->ByteOffset()");
    check_eq!(
        size,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView) as i32,
        c"kSize == static_cast<int>(dv->ByteLength())"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBuffer>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<DataView>::arrow(
                &raw const dv
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), dv->GetBuffer()).FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<ArrayBuffer>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), dv->Buffer()).FromJust()"
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_dv = Utils::open_direct_handle_data_view(Local::<DataView>::deref(&raw const dv));
    check!(
        !JSArrayBufferView::is_length_tracking(i_dv.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_dv->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_dv.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_dv->is_backed_by_rab()"
    );
}

pub static REGISTER_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_data_view() {
    RegisterThreadedTest::construct(REGISTER_DATA_VIEW.p(), Some(test_data_view), c"DataView".as_ptr());
}

pub static REGISTER_TEST_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_data_view() {
    CcTest::construct(
        REGISTER_TEST_DATA_VIEW.p(),
        Some(test_data_view),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"DataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DATA_VIEW.p());
}

pub unsafe fn test_shared_uint8_array() {
    typed_array_test_helper::<SharedArrayBuffer, Uint8Array, true>(EXTERNAL_UINT8_ARRAY, 0, 0xFF);
}

pub static REGISTER_SHARED_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_uint8_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT8_ARRAY.p(),
        Some(test_shared_uint8_array),
        c"SharedUint8Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_uint8_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_UINT8_ARRAY.p(),
        Some(test_shared_uint8_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT8_ARRAY.p());
}

pub unsafe fn test_shared_int8_array() {
    typed_array_test_helper_i8::<SharedArrayBuffer, true>(EXTERNAL_INT8_ARRAY, -0x80, 0x7F);
}

pub static REGISTER_SHARED_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_int8_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_INT8_ARRAY.p(),
        Some(test_shared_int8_array),
        c"SharedInt8Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_int8_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_INT8_ARRAY.p(),
        Some(test_shared_int8_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedInt8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_INT8_ARRAY.p());
}

pub unsafe fn test_shared_uint16_array() {
    typed_array_test_helper_u16::<SharedArrayBuffer, true>(EXTERNAL_UINT16_ARRAY, 0, 0xFFFF);
}

pub static REGISTER_SHARED_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_uint16_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT16_ARRAY.p(),
        Some(test_shared_uint16_array),
        c"SharedUint16Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_uint16_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_UINT16_ARRAY.p(),
        Some(test_shared_uint16_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT16_ARRAY.p());
}

pub unsafe fn test_shared_int16_array() {
    typed_array_test_helper_i16::<SharedArrayBuffer, true>(EXTERNAL_INT16_ARRAY, -0x8000, 0x7FFF);
}

pub static REGISTER_SHARED_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_int16_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_INT16_ARRAY.p(),
        Some(test_shared_int16_array),
        c"SharedInt16Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_int16_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_INT16_ARRAY.p(),
        Some(test_shared_int16_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedInt16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_INT16_ARRAY.p());
}

pub unsafe fn test_shared_uint32_array() {
    typed_array_test_helper_u32::<SharedArrayBuffer, true>(EXTERNAL_UINT32_ARRAY, 0, (2147483647u32 * 2 + 1) as isize);
}

pub static REGISTER_SHARED_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_uint32_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT32_ARRAY.p(),
        Some(test_shared_uint32_array),
        c"SharedUint32Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_uint32_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_UINT32_ARRAY.p(),
        Some(test_shared_uint32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT32_ARRAY.p());
}

pub unsafe fn test_shared_int32_array() {
    typed_array_test_helper_i32::<SharedArrayBuffer, true>(
        EXTERNAL_INT32_ARRAY,
        (-2147483647i32 - 1) as isize,
        2147483647,
    );
}

pub static REGISTER_SHARED_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_int32_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_INT32_ARRAY.p(),
        Some(test_shared_int32_array),
        c"SharedInt32Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_int32_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_INT32_ARRAY.p(),
        Some(test_shared_int32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedInt32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_INT32_ARRAY.p());
}

pub unsafe fn test_shared_float32_array() {
    typed_array_test_helper_f32::<SharedArrayBuffer, true>(EXTERNAL_FLOAT32_ARRAY, -500, 500);
}

pub static REGISTER_SHARED_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_float32_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_FLOAT32_ARRAY.p(),
        Some(test_shared_float32_array),
        c"SharedFloat32Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_float32_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_FLOAT32_ARRAY.p(),
        Some(test_shared_float32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedFloat32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_FLOAT32_ARRAY.p());
}

pub unsafe fn test_shared_float64_array() {
    typed_array_test_helper_f64::<SharedArrayBuffer, true>(EXTERNAL_FLOAT64_ARRAY, -500, 500);
}

pub static REGISTER_SHARED_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_float64_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_FLOAT64_ARRAY.p(),
        Some(test_shared_float64_array),
        c"SharedFloat64Array".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_float64_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_FLOAT64_ARRAY.p(),
        Some(test_shared_float64_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedFloat64Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_FLOAT64_ARRAY.p());
}

pub unsafe fn test_shared_uint8_clamped_array() {
    typed_array_test_helper::<SharedArrayBuffer, Uint8ClampedArray, true>(EXTERNAL_UINT8_CLAMPED_ARRAY, 0, 0xFF);
}

pub static REGISTER_SHARED_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_uint8_clamped_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT8_CLAMPED_ARRAY.p(),
        Some(test_shared_uint8_clamped_array),
        c"SharedUint8ClampedArray".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_uint8_clamped_array() {
    CcTest::construct(
        REGISTER_TEST_SHARED_UINT8_CLAMPED_ARRAY.p(),
        Some(test_shared_uint8_clamped_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint8ClampedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT8_CLAMPED_ARRAY.p());
}

pub unsafe fn test_shared_data_view() {
    let size: i32 = 50;
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab =
        SharedArrayBuffer::make_usize(isolate, (2 + size) as usize, BackingStoreInitializationMode::ZeroInitialized);
    let dv = DataView::make(Local::<ArrayBufferBase>::from_local_shared_array_buffer(ab), 2, size as usize);
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(Local::<
        ArrayBufferView,
    >::from_local_data_view(
        dv
    ));
    let _cmp = cmp_eq_impl_usize(
        2,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2u == dv->ByteOffset()");
    check_eq!(
        size,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView) as i32,
        c"kSize == static_cast<int>(dv->ByteLength())"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<SharedArrayBuffer>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer_base(ArrayBufferView::get_buffer(Local::<DataView>::arrow(
                &raw const dv
            )
                as *mut ArrayBufferView))
        )),
        c"ab->Equals(env.local(), dv->GetBuffer()).FromJust()"
    );
    check!(
        Maybe::<bool>::from_just_mut(&mut Value::equals(
            Local::<SharedArrayBuffer>::arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::from_local_array_buffer(ArrayBufferView::buffer(
                Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView
            ))
        )),
        c"ab->Equals(env.local(), dv->Buffer()).FromJust()"
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_dv = Utils::open_direct_handle_data_view(Local::<DataView>::deref(&raw const dv));
    check!(
        !JSArrayBufferView::is_length_tracking(i_dv.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_dv->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_dv.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_dv->is_backed_by_rab()"
    );
}

pub static REGISTER_SHARED_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_shared_data_view() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_DATA_VIEW.p(),
        Some(test_shared_data_view),
        c"SharedDataView".as_ptr(),
    );
}

pub static REGISTER_TEST_SHARED_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_shared_data_view() {
    CcTest::construct(
        REGISTER_TEST_SHARED_DATA_VIEW.p(),
        Some(test_shared_data_view),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_DATA_VIEW.p());
}

pub unsafe fn test_is_uint8_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint8Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::is_uint8_array(Local::<Value>::arrow(&raw const result)), v8_fatal, c"result->IsUint8Array()");
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint8_array(result.as_uint8_array()),
    );
}

pub static REGISTER_IS_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_uint8_array() {
    RegisterThreadedTest::construct(REGISTER_IS_UINT8_ARRAY.p(), Some(test_is_uint8_array), c"IsUint8Array".as_ptr());
}

pub static REGISTER_TEST_IS_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_uint8_array() {
    CcTest::construct(
        REGISTER_TEST_IS_UINT8_ARRAY.p(),
        Some(test_is_uint8_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT8_ARRAY.p());
}

pub unsafe fn test_is_int8_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Int8Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::is_int8_array(Local::<Value>::arrow(&raw const result)), v8_fatal, c"result->IsInt8Array()");
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(Local::<
        ArrayBufferView,
    >::from_local_int8_array(
        result.as_int8_array(),
    ));
}

pub static REGISTER_IS_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_int8_array() {
    RegisterThreadedTest::construct(REGISTER_IS_INT8_ARRAY.p(), Some(test_is_int8_array), c"IsInt8Array".as_ptr());
}

pub static REGISTER_TEST_IS_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_int8_array() {
    CcTest::construct(
        REGISTER_TEST_IS_INT8_ARRAY.p(),
        Some(test_is_int8_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsInt8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_INT8_ARRAY.p());
}

pub unsafe fn test_is_uint16_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint16Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::is_uint16_array(Local::<Value>::arrow(&raw const result)), v8_fatal, c"result->IsUint16Array()");
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint16_array(result.as_uint16_array()),
    );
}

pub static REGISTER_IS_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_uint16_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_UINT16_ARRAY.p(),
        Some(test_is_uint16_array),
        c"IsUint16Array".as_ptr(),
    );
}

pub static REGISTER_TEST_IS_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_uint16_array() {
    CcTest::construct(
        REGISTER_TEST_IS_UINT16_ARRAY.p(),
        Some(test_is_uint16_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT16_ARRAY.p());
}

pub unsafe fn test_is_int16_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Int16Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::is_int16_array(Local::<Value>::arrow(&raw const result)), v8_fatal, c"result->IsInt16Array()");
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int16_array(result.as_int16_array()),
    );
}

pub static REGISTER_IS_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_int16_array() {
    RegisterThreadedTest::construct(REGISTER_IS_INT16_ARRAY.p(), Some(test_is_int16_array), c"IsInt16Array".as_ptr());
}

pub static REGISTER_TEST_IS_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_int16_array() {
    CcTest::construct(
        REGISTER_TEST_IS_INT16_ARRAY.p(),
        Some(test_is_int16_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsInt16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_INT16_ARRAY.p());
}

pub unsafe fn test_is_uint32_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint32Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::is_uint32_array(Local::<Value>::arrow(&raw const result)), v8_fatal, c"result->IsUint32Array()");
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint32_array(result.as_uint32_array()),
    );
}

pub static REGISTER_IS_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_uint32_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_UINT32_ARRAY.p(),
        Some(test_is_uint32_array),
        c"IsUint32Array".as_ptr(),
    );
}

pub static REGISTER_TEST_IS_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_uint32_array() {
    CcTest::construct(
        REGISTER_TEST_IS_UINT32_ARRAY.p(),
        Some(test_is_uint32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT32_ARRAY.p());
}

pub unsafe fn test_is_int32_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Int32Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::is_int32_array(Local::<Value>::arrow(&raw const result)), v8_fatal, c"result->IsInt32Array()");
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int32_array(result.as_int32_array()),
    );
}

pub static REGISTER_IS_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_int32_array() {
    RegisterThreadedTest::construct(REGISTER_IS_INT32_ARRAY.p(), Some(test_is_int32_array), c"IsInt32Array".as_ptr());
}

pub static REGISTER_TEST_IS_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_int32_array() {
    CcTest::construct(
        REGISTER_TEST_IS_INT32_ARRAY.p(),
        Some(test_is_int32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsInt32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_INT32_ARRAY.p());
}

pub unsafe fn test_is_float32_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Float32Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(
        Value::is_float32_array(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsFloat32Array()"
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float32_array(result.as_float32_array()),
    );
}

pub static REGISTER_IS_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_float32_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_FLOAT32_ARRAY.p(),
        Some(test_is_float32_array),
        c"IsFloat32Array".as_ptr(),
    );
}

pub static REGISTER_TEST_IS_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_float32_array() {
    CcTest::construct(
        REGISTER_TEST_IS_FLOAT32_ARRAY.p(),
        Some(test_is_float32_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsFloat32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_FLOAT32_ARRAY.p());
}

pub unsafe fn test_is_float64_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Float64Array(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(
        Value::is_float64_array(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsFloat64Array()"
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float64_array(result.as_float64_array()),
    );
}

pub static REGISTER_IS_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_float64_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_FLOAT64_ARRAY.p(),
        Some(test_is_float64_array),
        c"IsFloat64Array".as_ptr(),
    );
}

pub static REGISTER_TEST_IS_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_float64_array() {
    CcTest::construct(
        REGISTER_TEST_IS_FLOAT64_ARRAY.p(),
        Some(test_is_float64_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsFloat64Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_FLOAT64_ARRAY.p());
}

pub unsafe fn test_is_uint8_clamped_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint8ClampedArray(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(
        Value::is_uint8_clamped_array(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsUint8ClampedArray()"
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint8_clamped_array(result.as_uint8_clamped_array()),
    );
}

pub static REGISTER_IS_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_uint8_clamped_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_UINT8_CLAMPED_ARRAY.p(),
        Some(test_is_uint8_clamped_array),
        c"IsUint8ClampedArray".as_ptr(),
    );
}

pub static REGISTER_TEST_IS_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_uint8_clamped_array() {
    CcTest::construct(
        REGISTER_TEST_IS_UINT8_CLAMPED_ARRAY.p(),
        Some(test_is_uint8_clamped_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint8ClampedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT8_CLAMPED_ARRAY.p());
}

pub unsafe fn test_is_data_view() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new DataView(ab)".as_ptr());
    rt::check!(
        Value::is_array_buffer_view(Local::<Value>::arrow(&raw const result)),
        v8_fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::is_data_view(Local::<Value>::arrow(&raw const result)), v8_fatal, c"result->IsDataView()");
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(Local::<
        ArrayBufferView,
    >::from_local_data_view(
        result.as_data_view(),
    ));
}

pub static REGISTER_IS_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_is_data_view() {
    RegisterThreadedTest::construct(REGISTER_IS_DATA_VIEW.p(), Some(test_is_data_view), c"IsDataView".as_ptr());
}

pub static REGISTER_TEST_IS_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_is_data_view() {
    CcTest::construct(
        REGISTER_TEST_IS_DATA_VIEW.p(),
        Some(test_is_data_view),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_DATA_VIEW.p());
}

pub unsafe fn test_internal_fields_on_typed_array() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer = ArrayBuffer::make_usize(isolate, 1, BackingStoreInitializationMode::ZeroInitialized);
    let array = Uint8Array::make(Local::<ArrayBufferBase>::from_local_array_buffer(buffer), 0, 1);
    for i in 0..ArrayBufferView::INTERNAL_FIELD_COUNT {
        let _cmp = cmp_eq_impl_void(
            std::ptr::null_mut::<rt::c_void>(),
            v8_object::Object::get_aligned_pointer_from_internal_field(
                Local::<Uint8Array>::arrow(&raw const array) as *mut v8_object::Object,
                i,
                EMBEDDER_DATA_TYPE_TAG_DEFAULT,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"static_cast<void*>(nullptr) == array->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)");
    }
}

pub static REGISTER_TEST_INTERNAL_FIELDS_ON_TYPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_internal_fields_on_typed_array() {
    CcTest::construct(
        REGISTER_TEST_INTERNAL_FIELDS_ON_TYPED_ARRAY.p(),
        Some(test_internal_fields_on_typed_array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"InternalFieldsOnTypedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERNAL_FIELDS_ON_TYPED_ARRAY.p());
}

pub unsafe fn test_internal_fields_on_data_view() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer = ArrayBuffer::make_usize(isolate, 1, BackingStoreInitializationMode::ZeroInitialized);
    let array = DataView::make(Local::<ArrayBufferBase>::from_local_array_buffer(buffer), 0, 1);
    for i in 0..ArrayBufferView::INTERNAL_FIELD_COUNT {
        let _cmp = cmp_eq_impl_void(
            std::ptr::null_mut::<rt::c_void>(),
            v8_object::Object::get_aligned_pointer_from_internal_field(
                Local::<DataView>::arrow(&raw const array) as *mut v8_object::Object,
                i,
                EMBEDDER_DATA_TYPE_TAG_DEFAULT,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"static_cast<void*>(nullptr) == array->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)");
    }
}

pub static REGISTER_TEST_INTERNAL_FIELDS_ON_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_internal_fields_on_data_view() {
    CcTest::construct(
        REGISTER_TEST_INTERNAL_FIELDS_ON_DATA_VIEW.p(),
        Some(test_internal_fields_on_data_view),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"InternalFieldsOnDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERNAL_FIELDS_ON_DATA_VIEW.p());
}

pub unsafe fn test_detached_array_buffer_views_pretend_offset_and_length_are_zero() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer = Local::<ArrayBuffer>::cast(compile_run_str(
        c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); ab".as_ptr(),
    ));
    let fixed_length_ta = Uint16Array::make(Local::<ArrayBufferBase>::from_local_array_buffer(buffer), 2, 1);
    // Length-tracking TypedArrays cannot (yet) be constructed via the API.
    let length_tracking_ta = Local::<Uint16Array>::cast(compile_run_str(c"new Uint16Array(ab, 2)".as_ptr()));
    // RAB/GSAB-backed DataViews cannot (yet) be constructed via the API.
    let fixed_length_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1, 1)".as_ptr()));
    let length_tracking_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1)".as_ptr()));
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2 == fixed_length_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2 == length_tracking_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1 == fixed_length_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1 == length_tracking_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2 == fixed_length_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        98,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"98 == length_tracking_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1 == fixed_length_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        99,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"99 == length_tracking_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"1 == fixed_length_ta->Length()");
    let _cmp = cmp_eq_impl_i32_usize(
        49,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"49 == length_tracking_ta->Length()");
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const buffer), Local::<Value>::new()).check();
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_ta->Length()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_ta->Length()");
}

pub static REGISTER_TEST_DETACHED_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_detached_array_buffer_views_pretend_offset_and_length_are_zero() {
    CcTest::construct(
        REGISTER_TEST_DETACHED_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p(),
        Some(test_detached_array_buffer_views_pretend_offset_and_length_are_zero),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"DetachedArrayBufferViewsPretendOffsetAndLengthAreZero".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DETACHED_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p());
}

pub unsafe fn test_out_of_bounds_array_buffer_views_pretend_offset_and_length_are_zero() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer = Local::<ArrayBuffer>::cast(compile_run_str(
        c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); ab".as_ptr(),
    ));
    let fixed_length_ta = Uint16Array::make(Local::<ArrayBufferBase>::from_local_array_buffer(buffer), 2, 1);
    // Length-tracking TypedArrays cannot (yet) be constructed via the API.
    let length_tracking_ta = Local::<Uint16Array>::cast(compile_run_str(c"new Uint16Array(ab, 2)".as_ptr()));
    // RAB/GSAB-backed DataViews cannot (yet) be constructed via the API.
    let fixed_length_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1, 1)".as_ptr()));
    let length_tracking_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1)".as_ptr()));
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2 == fixed_length_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2 == length_tracking_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1 == fixed_length_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1 == length_tracking_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"2 == fixed_length_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        98,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"98 == length_tracking_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1 == fixed_length_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        99,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"99 == length_tracking_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"1 == fixed_length_ta->Length()");
    let _cmp = cmp_eq_impl_i32_usize(
        49,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"49 == length_tracking_ta->Length()");
    compile_run_str(c"ab.resize(0)".as_ptr());
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_ta->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_ta->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_dv->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"0 == fixed_length_ta->Length()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        TypedArray::length(Local::<Uint16Array>::arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, v8_fatal, c"0 == length_tracking_ta->Length()");
}

pub static REGISTER_TEST_OUT_OF_BOUNDS_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_out_of_bounds_array_buffer_views_pretend_offset_and_length_are_zero() {
    CcTest::construct(
        REGISTER_TEST_OUT_OF_BOUNDS_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p(),
        Some(test_out_of_bounds_array_buffer_views_pretend_offset_and_length_are_zero),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OUT_OF_BOUNDS_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p());
}

pub unsafe fn test_on_heap_has_buffer(array_name: *const i8, elem_size: usize) {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(source, array<i8, 128>);
    // Test on-heap sizes.
    let mut size: usize = 0;
    while size <= JSTypedArray::MAX_SIZE_IN_HEAP {
        let length: usize = rt::div(size, elem_size);
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 128>, 128>(source),
            c"new %sArray(%zu)".as_ptr(),
            rt::va!(array_name, length),
        );
        let typed_array = Local::<TypedArray>::cast(compile_run_str(array::<i8, 128>::data(source)));
        check_eq_3!(
            length,
            TypedArray::length(Local::<TypedArray>::arrow(&raw const typed_array)),
            c"length == typed_array->Length()"
        );
        // Should not (yet) have a buffer.
        check!(
            !ArrayBufferView::has_buffer(Local::<TypedArray>::arrow(&raw const typed_array) as *const ArrayBufferView),
            c"!typed_array->HasBuffer()"
        );
        // Get the buffer and check its length.
        let i_typed_array = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const typed_array));
        let i_array_buffer1 =
            JSTypedArray::get_buffer(i_typed_array.arrow().arrow().arrow(), LocalContext::i_isolate(env));
        check_eq_3!(
            size,
            JSArrayBuffer::byte_length(i_array_buffer1.arrow().arrow()),
            c"size == i_array_buffer1->byte_length()"
        );
        check!(
            ArrayBufferView::has_buffer(Local::<TypedArray>::arrow(&raw const typed_array) as *const ArrayBufferView),
            c"typed_array->HasBuffer()"
        );
        // Should have the same buffer each time.
        let i_array_buffer2 =
            JSTypedArray::get_buffer(i_typed_array.arrow().arrow().arrow(), LocalContext::i_isolate(env));
        check!(
            i_array_buffer1.base.is_identical_to_handle_base(i_array_buffer2.base),
            c"i_array_buffer1.is_identical_to(i_array_buffer2)"
        );
        size = size.wrapping_add(elem_size);
    }
}

pub unsafe fn test_off_heap_has_buffer(array_name: *const i8, elem_size: usize) {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(source, array<i8, 128>);
    // Test off-heap sizes.
    let mut size = JSTypedArray::MAX_SIZE_IN_HEAP;
    for _ in 0..3i32 {
        let length: usize = 1usize.wrapping_add(rt::div(size, elem_size));
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 128>, 128>(source),
            c"new %sArray(%zu)".as_ptr(),
            rt::va!(array_name, length),
        );
        let typed_array = Local::<TypedArray>::cast(compile_run_str(array::<i8, 128>::data(source)));
        check_eq_3!(
            length,
            TypedArray::length(Local::<TypedArray>::arrow(&raw const typed_array)),
            c"length == typed_array->Length()"
        );
        // Should already have a buffer.
        check!(
            ArrayBufferView::has_buffer(Local::<TypedArray>::arrow(&raw const typed_array) as *const ArrayBufferView),
            c"typed_array->HasBuffer()"
        );
        // Get the buffer and check its length.
        let i_typed_array = Utils::open_direct_handle_typed_array(Local::<TypedArray>::deref(&raw const typed_array));
        let i_array_buffer1 =
            JSTypedArray::get_buffer(i_typed_array.arrow().arrow().arrow(), LocalContext::i_isolate(env));
        check_eq_3!(
            length.wrapping_mul(elem_size),
            JSArrayBuffer::byte_length(i_array_buffer1.arrow().arrow()),
            c"length * elem_size == i_array_buffer1->byte_length()"
        );
        size = size.wrapping_mul(2);
    }
}

pub unsafe fn test_off_heap_uint8_has_buffer() { test_off_heap_has_buffer(c"Uint8".as_ptr(), 1); }

pub unsafe fn test_on_heap_uint8_array_has_buffer() { test_on_heap_has_buffer(c"Uint8".as_ptr(), 1); }

pub static REGISTER_TEST_OFF_HEAP_UINT8_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_uint8_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_UINT8_HAS_BUFFER.p(),
        Some(test_off_heap_uint8_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Uint8_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_UINT8_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_UINT8_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_uint8_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_UINT8_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_uint8_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Uint8Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_UINT8_ARRAY_HAS_BUFFER.p());
}

pub unsafe fn test_off_heap_int8_has_buffer() { test_off_heap_has_buffer(c"Int8".as_ptr(), 1); }

pub unsafe fn test_on_heap_int8_array_has_buffer() { test_on_heap_has_buffer(c"Int8".as_ptr(), 1); }

pub static REGISTER_TEST_OFF_HEAP_INT8_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_int8_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_INT8_HAS_BUFFER.p(),
        Some(test_off_heap_int8_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Int8_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_INT8_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_INT8_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_int8_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_INT8_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_int8_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Int8Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_INT8_ARRAY_HAS_BUFFER.p());
}

pub unsafe fn test_off_heap_uint16_has_buffer() { test_off_heap_has_buffer(c"Uint16".as_ptr(), 2); }

pub unsafe fn test_on_heap_uint16_array_has_buffer() { test_on_heap_has_buffer(c"Uint16".as_ptr(), 2); }

pub static REGISTER_TEST_OFF_HEAP_UINT16_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_uint16_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_UINT16_HAS_BUFFER.p(),
        Some(test_off_heap_uint16_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Uint16_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_UINT16_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_UINT16_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_uint16_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_UINT16_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_uint16_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Uint16Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_UINT16_ARRAY_HAS_BUFFER.p());
}

pub unsafe fn test_off_heap_int16_has_buffer() { test_off_heap_has_buffer(c"Int16".as_ptr(), 2); }

pub unsafe fn test_on_heap_int16_array_has_buffer() { test_on_heap_has_buffer(c"Int16".as_ptr(), 2); }

pub static REGISTER_TEST_OFF_HEAP_INT16_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_int16_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_INT16_HAS_BUFFER.p(),
        Some(test_off_heap_int16_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Int16_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_INT16_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_INT16_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_int16_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_INT16_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_int16_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Int16Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_INT16_ARRAY_HAS_BUFFER.p());
}

pub unsafe fn test_off_heap_uint32_has_buffer() { test_off_heap_has_buffer(c"Uint32".as_ptr(), 4); }

pub unsafe fn test_on_heap_uint32_array_has_buffer() { test_on_heap_has_buffer(c"Uint32".as_ptr(), 4); }

pub static REGISTER_TEST_OFF_HEAP_UINT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_uint32_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_UINT32_HAS_BUFFER.p(),
        Some(test_off_heap_uint32_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Uint32_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_UINT32_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_UINT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_uint32_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_UINT32_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_uint32_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Uint32Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_UINT32_ARRAY_HAS_BUFFER.p());
}

pub unsafe fn test_off_heap_int32_has_buffer() { test_off_heap_has_buffer(c"Int32".as_ptr(), 4); }

pub unsafe fn test_on_heap_int32_array_has_buffer() { test_on_heap_has_buffer(c"Int32".as_ptr(), 4); }

pub static REGISTER_TEST_OFF_HEAP_INT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_int32_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_INT32_HAS_BUFFER.p(),
        Some(test_off_heap_int32_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Int32_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_INT32_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_INT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_int32_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_INT32_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_int32_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Int32Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_INT32_ARRAY_HAS_BUFFER.p());
}

pub unsafe fn test_off_heap_float32_has_buffer() { test_off_heap_has_buffer(c"Float32".as_ptr(), 4); }

pub unsafe fn test_on_heap_float32_array_has_buffer() { test_on_heap_has_buffer(c"Float32".as_ptr(), 4); }

pub static REGISTER_TEST_OFF_HEAP_FLOAT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_float32_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_FLOAT32_HAS_BUFFER.p(),
        Some(test_off_heap_float32_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Float32_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_FLOAT32_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_FLOAT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_float32_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_FLOAT32_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_float32_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Float32Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_FLOAT32_ARRAY_HAS_BUFFER.p());
}

pub unsafe fn test_off_heap_float64_has_buffer() { test_off_heap_has_buffer(c"Float64".as_ptr(), 8); }

pub unsafe fn test_on_heap_float64_array_has_buffer() { test_on_heap_has_buffer(c"Float64".as_ptr(), 8); }

pub static REGISTER_TEST_OFF_HEAP_FLOAT64_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_off_heap_float64_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_OFF_HEAP_FLOAT64_HAS_BUFFER.p(),
        Some(test_off_heap_float64_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Float64_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_FLOAT64_HAS_BUFFER.p());
}

pub static REGISTER_TEST_ON_HEAP_FLOAT64_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_on_heap_float64_array_has_buffer() {
    CcTest::construct(
        REGISTER_TEST_ON_HEAP_FLOAT64_ARRAY_HAS_BUFFER.p(),
        Some(test_on_heap_float64_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Float64Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_FLOAT64_ARRAY_HAS_BUFFER.p());
}
