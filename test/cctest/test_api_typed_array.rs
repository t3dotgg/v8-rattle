// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-typed-array.cc

use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, ArrayBufferView, BackingStore, DataView, SharedArrayBuffer,
    backing_store_initialization_mode,
};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_local_handle::{HandleScope, Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::kEmbedderDataTypeTagDefault;
use crate::include::v8_primitive::{Integer, String_};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_template::ObjectTemplate;
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, TypedArray, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
use crate::include::v8_value::Value;
use crate::lib::__math::traits::isnan_f64;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_bool_bool, CmpEQImpl_i32_usize, CmpEQImpl_usize, CmpEQImpl_usize_usize, CmpEQImpl_void_ptr_void_ptr,
    V8_Fatal, base_CmpEQImpl_T_T_424_52daf,
};
use crate::src::base::strings::SNPrintF;
use crate::src::common::globals::{
    ExternalArrayType, kExternalFloat32Array, kExternalFloat64Array, kExternalInt16Array, kExternalInt32Array,
    kExternalInt8Array, kExternalUint16Array, kExternalUint32Array, kExternalUint8Array, kExternalUint8ClampedArray,
};
use crate::src::copies::base::logging::CmpEQImpl_isize_isize;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValue, v8_flags};
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_4a3b5;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView, JSTypedArray};
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::{JSAny, internal_Union_e13b5};
use crate::test_::cctest::cctest::{CcTest, CompileRun, LocalContext, RegisterThreadedTest, v8_str};
use crate::test_::cctest::heap::heap_utils::InvokeMajorGC;
use crate::test_::cctest::test_api::CheckInternalFieldsAreZero;

pub unsafe fn CheckElementValue(isolate: *mut Isolate, expected: i32, obj: DirectHandle<JSAny>, offset: i32) {
    let element = Object::GetElement(isolate, obj, offset as u32).ToHandleChecked().internal_op_deref_const_2e33d();
    let _cmp = base_CmpEQImpl_T_T_424_52daf(expected, Smi::ToInt(element));
    rt::check!(_cmp, V8_Fatal, c"expected == i::Smi::ToInt(element)");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_f64(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut f64;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as f64;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_f32(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut f32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as f32;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_i32(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut i32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_i16(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut i16;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as i16;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_i8(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut i8;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as i8;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_u8(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u8;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u8;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_u32(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u32;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u32;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn ObjectWithExternalArrayTestHelper_u16(
    v8_isolate: *mut crate::include::v8_isolate::Isolate,
    context: Local<Context>,
    obj: Local<TypedArray>,
    element_count: i32,
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let jsobj = Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const obj), false);
    let isolate = v8_isolate as *mut Isolate;
    Maybe::<bool>::v8_FromJust_d919d(
        &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
            Local::<TypedArray>::op_arrow(&raw const obj) as *mut crate::include::v8_object::Object,
            context,
            Local::<Value>::new_T_373::<String_>(v8_str(c"field".as_ptr())),
            Local::<Value>::new_T_373::<Integer>(Integer::New(v8_isolate, 1503)),
        ),
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(
            &mut crate::include::v8_object::Object::Set_Local_Context_Local_Value_Local_Value(
                Local::<crate::include::v8_object::Object>::op_arrow(&Context::Global(Local::<Context>::op_arrow(
                    &raw const context
                ))),
                context,
                Local::<Value>::new_T_373::<String_>(v8_str(c"ext_array".as_ptr())),
                Local::<Value>::new_T_373::<TypedArray>(obj)
            )
        ),
        V8_Fatal,
        c"context->Global()->Set(context, v8_str(\"ext_array\"), obj).FromJust()"
    );
    let mut result = CompileRun(c"ext_array.field".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1503,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1503 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[1]".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        1,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == result->Int32Value(context).FromJust()");
    // Check assigned smis
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned smis
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i] = ext_array[i] = -i;}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned smis in reverse order
    result = CompileRun(c"for (var i = 8; --i >= 0; ) {  ext_array[i] = i;}var sum = 0;for (var i = 0; i < 8; i++) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check pass through of assigned HeapNumbers
    result = CompileRun(
        c"var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i] = ext_array[i] = (-i * 0.5);}sum;".as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        -28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"-28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers
    result = CompileRun(c"for (var i = 0; i < 16; i+=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Check assigned HeapNumbers in reverse order
    result = CompileRun(c"for (var i = 14; i >= 0; i-=2) {  ext_array[i] = (i * 0.5);}var sum = 0;for (var i = 0; i < 16; i+=2) {  sum += ext_array[i];}sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    rt::local!(test_buf, __Cr_array_b7f31<i8, 1024>);
    // Check legal boundary conditions.
    // The repeated loads and stores ensure the ICs are exercised.
    let boundary_program: *const i8 = c"var res = 0;for (var i = 0; i < 16; i++) {  ext_array[i] = %lld;  if (i > 8) {    res = ext_array[i];  }}res;".as_ptr();
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(low));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        low,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"low == result->IntegerValue(context).FromJust()");
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), boundary_program, rt::va!(high));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    let _cmp = CmpEQImpl_isize_isize(
        high,
        Maybe::<isize>::v8_FromJust_d919d(&mut Value::IntegerValue(
            Local::<Value>::op_arrow(&raw const result),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"high == result->IntegerValue(context).FromJust()");
    // Check misprediction of type in IC.
    result = CompileRun(c"var tmp_array = ext_array;var sum = 0;for (var i = 0; i < 8; i++) {  tmp_array[i] = i;  sum += tmp_array[i];  if (i == 4) {    tmp_array = {};  }}sum;".as_ptr());
    // Force GC to trigger verification.
    InvokeMajorGC(CcTest::heap());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        28,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"28 == result->Int32Value(context).FromJust()");
    // Make sure out-of-range loads do not throw.
    SNPrintF(
        __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf),
        c"var caught_exception = false;try {  ext_array[%d];} catch (e) {  caught_exception = true;}caught_exception;"
            .as_ptr(),
        rt::va!(element_count),
    );
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Make sure out-of-range stores do not throw.
    SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"var caught_exception = false;try {  ext_array[%d] = 1;} catch (e) {  caught_exception = true;}caught_exception;".as_ptr(), rt::va!(element_count));
    result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
    rt::check!(
        !Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
        V8_Fatal,
        c"!result->BooleanValue(v8_isolate)"
    );
    // Check other boundary conditions, values and operations.
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[7] = undefined;}ext_array[7];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        0,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
    if array_type == kExternalFloat64Array || array_type == kExternalFloat32Array {
        rt::check!(isnan_f64(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7).ToHandleChecked().internal_op_deref_const_2e33d(), SourceLocation::CurrentIfDebug()))), V8_Fatal, c"std::isnan(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 7).ToHandleChecked())))");
    } else {
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 7);
    }
    result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[6] = '2.3';}ext_array[6];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(context).FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        2,
        rt::f64_to_i32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
            internal_Union_e13b5<Smi, HeapNumber>,
        >(
            Object::GetElement(isolate, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 6)
                .ToHandleChecked()
                .internal_op_deref_const_2e33d(),
            SourceLocation::CurrentIfDebug(),
        ))),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == static_cast<int>(i::Object::NumberValue(Cast<i::Number>( *i::Object::GetElement(isolate, jsobj, 6).ToHandleChecked())))");
    if array_type != kExternalFloat32Array && array_type != kExternalFloat64Array {
        // Though the specification doesn't state it, be explicit about
        // converting NaNs and +/-Infinity to zero.
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = NaN;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = Infinity;}ext_array[5];".as_ptr());
        let expected_value: i32 = if array_type == kExternalUint8ClampedArray { 255 } else { 0 };
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            expected_value,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"expected_value == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, expected_value, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        result = CompileRun(c"for (var i = 0; i < 8; i++) {  ext_array[i] = 5;}for (var i = 0; i < 8; i++) {  ext_array[i] = -Infinity;}ext_array[5];".as_ptr());
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            0,
            Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
                Local::<Value>::op_arrow(&raw const result),
                context,
            )),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(context).FromJust()");
        CheckElementValue(isolate, 0, DirectHandle::<JSAny>::new_T_669::<JSTypedArray>(jsobj), 5);
        // Check truncation behavior of integral arrays.
        let unsigned_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [0, 10];".as_ptr();
        let signed_data: *const i8 =
            c"var source_data = [0.6, 10.6, -0.6, -10.6];var expected_results = [0, 10, 0, -10];".as_ptr();
        let pixel_data: *const i8 = c"var source_data = [0.6, 10.6];var expected_results = [1, 11];".as_ptr();
        let is_unsigned = array_type == kExternalUint8Array
            || array_type == kExternalUint16Array
            || array_type == kExternalUint32Array;
        let is_pixel_data = array_type == kExternalUint8ClampedArray;
        SNPrintF(__Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<1024>(test_buf), c"%svar all_passed = true;for (var i = 0; i < source_data.length; i++) {  for (var j = 0; j < 8; j++) {    ext_array[j] = source_data[i];  }  all_passed = all_passed &&               (ext_array[5] == expected_results[i]);}all_passed;".as_ptr(), rt::va!(if is_unsigned { unsigned_data } else if is_pixel_data { pixel_data } else { signed_data }));
        result = CompileRun(__Cr_array_b7f31::<i8, 1024>::data(test_buf));
        rt::check!(
            Value::BooleanValue(Local::<Value>::op_arrow(&raw const result), v8_isolate),
            V8_Fatal,
            c"result->BooleanValue(v8_isolate)"
        );
    }
    let data_ptr = JSTypedArray::DataPtr(jsobj.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut u16;
    for i in 0..element_count {
        *data_ptr.offset(i as isize) = i as u16;
    }
    let old_natives_flag_sentry = (*v8_flags.p()).allow_natives_syntax.to_bool();
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, true);
    // Test complex assignments
    result = CompileRun(c"function ee_op_test_complex_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (ext_array[i] += 1);   sum += (ext_array[i] -= 1); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_complex_func);sum=0;sum=ee_op_test_complex_func(sum);sum=ee_op_test_complex_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_complex_func);sum=ee_op_test_complex_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    // Test count operations
    result = CompileRun(c"function ee_op_test_count_func(sum) { for (var i = 0; i < 40; ++i) {   sum += (++ext_array[i]);   sum += (--ext_array[i]); }  return sum;};%PrepareFunctionForOptimization(ee_op_test_count_func);sum=0;sum=ee_op_test_count_func(sum);sum=ee_op_test_count_func(sum);%OptimizeFunctionOnNextCall(ee_op_test_count_func);sum=ee_op_test_count_func(sum);sum;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        4800,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"4800 == result->Int32Value(context).FromJust()");
    FlagValue::<bool>::Set_bool(&raw mut (*v8_flags.p()).allow_natives_syntax, old_natives_flag_sentry);
    result = CompileRun(c"ext_array[3] = 33;delete ext_array[3];ext_array[3];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        33,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"33 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"ext_array[0] = 10; ext_array[1] = 11;ext_array[2] = 12; ext_array[3] = 13;try { ext_array.__defineGetter__('2', function() { return 120; }); }catch (e) { }ext_array[2];".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        12,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"12 == result->Int32Value(context).FromJust()");
    result = CompileRun(c"var js_array = new Array(40);js_array[0] = 77;js_array;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(
        c"ext_array[1] = 23;ext_array.__proto__ = [];js_array.__proto__ = ext_array;js_array.concat(ext_array);"
            .as_ptr(),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        77,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"0".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"77 == v8::Object::Cast(*result) ->Get(context, v8_str(\"0\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(
            Local::<Value>::op_arrow(&MaybeLocal::<Value>::ToLocalChecked(
                &mut crate::include::v8_object::Object::Get_Local_Context_Local_Value(
                    crate::include::v8_object::Object::Cast(Local::<Value>::op_deref(&raw const result)),
                    context,
                    Local::<Value>::new_T_373::<String_>(v8_str(c"1".as_ptr())),
                ),
            )),
            context,
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == v8::Object::Cast(*result) ->Get(context, v8_str(\"1\")) .ToLocalChecked() ->Int32Value(context) .FromJust()");
    result = CompileRun(c"ext_array[1] = 23;".as_ptr());
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        23,
        Maybe::<i32>::v8_FromJust_d919d(&mut Value::Int32Value(Local::<Value>::op_arrow(&raw const result), context)),
    );
    rt::check!(_cmp, V8_Fatal, c"23 == result->Int32Value(context).FromJust()");
}

pub unsafe fn TypedArrayTestHelper_f64_Float64Array_ArrayBuffer(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<f64>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Float64Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<f64>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Float64Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Float64Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<f64>(),
        ArrayBufferView::ByteOffset(Local::<Float64Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<f64>()),
        ArrayBufferView::ByteLength(Local::<Float64Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Float64Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Float64Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Float64Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut f64)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as f64;
    }
    ObjectWithExternalArrayTestHelper_f64(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Float64Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Float64Array_ptr(Local::<Float64Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_f64_Float64Array_a566(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<f64>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Float64Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<f64>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Float64Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Float64Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<f64>(),
        ArrayBufferView::ByteOffset(Local::<Float64Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<f64>()),
        ArrayBufferView::ByteLength(Local::<Float64Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Float64Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Float64Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Float64Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut f64)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as f64;
    }
    ObjectWithExternalArrayTestHelper_f64(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Float64Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Float64Array_ptr(Local::<Float64Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_f32_Float32Array_ArrayBuffer(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<f32>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Float32Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<f32>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Float32Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Float32Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<f32>(),
        ArrayBufferView::ByteOffset(Local::<Float32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<f32>()),
        ArrayBufferView::ByteLength(Local::<Float32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Float32Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Float32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Float32Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut f32)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as f32;
    }
    ObjectWithExternalArrayTestHelper_f32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Float32Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Float32Array_ptr(Local::<Float32Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_f32_Float32Array_3967(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<f32>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Float32Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<f32>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Float32Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Float32Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<f32>(),
        ArrayBufferView::ByteOffset(Local::<Float32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<f32>()),
        ArrayBufferView::ByteLength(Local::<Float32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Float32Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Float32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Float32Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut f32)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as f32;
    }
    ObjectWithExternalArrayTestHelper_f32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Float32Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Float32Array_ptr(Local::<Float32Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_i32_Int32Array_ArrayBuffer(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<i32>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Int32Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<i32>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int32Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Int32Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<i32>(),
        ArrayBufferView::ByteOffset(Local::<Int32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<i32>()),
        ArrayBufferView::ByteLength(Local::<Int32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Int32Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Int32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Int32Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut i32)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i;
    }
    ObjectWithExternalArrayTestHelper_i32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Int32Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Int32Array_ptr(Local::<Int32Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_i32_Int32Array_SharedArrayBuffer(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<i32>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Int32Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<i32>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int32Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Int32Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<i32>(),
        ArrayBufferView::ByteOffset(Local::<Int32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<i32>()),
        ArrayBufferView::ByteLength(Local::<Int32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Int32Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Int32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Int32Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut i32)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i;
    }
    ObjectWithExternalArrayTestHelper_i32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Int32Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Int32Array_ptr(Local::<Int32Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_i16_Int16Array_ArrayBuffer(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<i16>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Int16Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<i16>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int16Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Int16Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<i16>(),
        ArrayBufferView::ByteOffset(Local::<Int16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<i16>()),
        ArrayBufferView::ByteLength(Local::<Int16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Int16Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Int16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Int16Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut i16)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as i16;
    }
    ObjectWithExternalArrayTestHelper_i16(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Int16Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Int16Array_ptr(Local::<Int16Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_i16_Int16Array_SharedArrayBuffer(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<i16>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Int16Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<i16>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int16Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Int16Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<i16>(),
        ArrayBufferView::ByteOffset(Local::<Int16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<i16>()),
        ArrayBufferView::ByteLength(Local::<Int16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Int16Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Int16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Int16Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut i16)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as i16;
    }
    ObjectWithExternalArrayTestHelper_i16(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Int16Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Int16Array_ptr(Local::<Int16Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_i8_Int8Array_ArrayBuffer(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<i8>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Int8Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<i8>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int8Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Int8Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<i8>(),
        ArrayBufferView::ByteOffset(Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<i8>()),
        ArrayBufferView::ByteLength(Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Int8Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(
                Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut i8)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as i8;
    }
    ObjectWithExternalArrayTestHelper_i8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Int8Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Int8Array_ptr(Local::<Int8Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_i8_Int8Array_SharedArrayBuffer(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<i8>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Int8Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<i8>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int8Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Int8Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<i8>(),
        ArrayBufferView::ByteOffset(Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<i8>()),
        ArrayBufferView::ByteLength(Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Int8Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(
                Local::<Int8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut i8)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as i8;
    }
    ObjectWithExternalArrayTestHelper_i8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Int8Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Int8Array_ptr(Local::<Int8Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u8_Uint8Array_ArrayBuffer(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u8>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint8Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<u8>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint8Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint8Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u8>(),
        ArrayBufferView::ByteOffset(Local::<Uint8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u8>()),
        ArrayBufferView::ByteLength(Local::<Uint8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Uint8Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Uint8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint8Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u8)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u8;
    }
    ObjectWithExternalArrayTestHelper_u8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint8Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Uint8Array_ptr(Local::<Uint8Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u8_Uint8Array_SharedArrayBuffer(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u8>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint8Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<u8>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint8Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint8Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u8>(),
        ArrayBufferView::ByteOffset(Local::<Uint8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u8>()),
        ArrayBufferView::ByteLength(Local::<Uint8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Uint8Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Uint8Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint8Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u8)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u8;
    }
    ObjectWithExternalArrayTestHelper_u8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint8Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Uint8Array_ptr(Local::<Uint8Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u8_Uint8ClampedArray_ArrayBuffer(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u8>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint8ClampedArray::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<u8>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint8ClampedArray>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u8>(),
        ArrayBufferView::ByteOffset(Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u8>()),
        ArrayBufferView::ByteLength(Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(
                Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(Local::<
            Uint8ClampedArray,
        >::op_arrow(
            &raw const ta
        )
            as *mut ArrayBufferView))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint8ClampedArray>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u8)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u8;
    }
    ObjectWithExternalArrayTestHelper_u8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint8ClampedArray>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta =
        Utils::OpenDirectHandle_Uint8ClampedArray_ptr(Local::<Uint8ClampedArray>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u8_1f1f(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u8>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint8ClampedArray::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<u8>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint8ClampedArray>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u8>(),
        ArrayBufferView::ByteOffset(Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u8>()),
        ArrayBufferView::ByteLength(Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(
                Local::<Uint8ClampedArray>::op_arrow(&raw const ta) as *mut ArrayBufferView
            ))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(Local::<
            Uint8ClampedArray,
        >::op_arrow(
            &raw const ta
        )
            as *mut ArrayBufferView))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint8ClampedArray>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u8)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u8;
    }
    ObjectWithExternalArrayTestHelper_u8(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint8ClampedArray>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta =
        Utils::OpenDirectHandle_Uint8ClampedArray_ptr(Local::<Uint8ClampedArray>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u32_Uint32Array_ArrayBuffer(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u32>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint32Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<u32>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint32Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint32Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u32>(),
        ArrayBufferView::ByteOffset(Local::<Uint32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u32>()),
        ArrayBufferView::ByteLength(Local::<Uint32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Uint32Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Uint32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint32Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u32)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u32;
    }
    ObjectWithExternalArrayTestHelper_u32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint32Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Uint32Array_ptr(Local::<Uint32Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u32_Uint32Array_0a9e(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u32>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint32Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<u32>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint32Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint32Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u32>(),
        ArrayBufferView::ByteOffset(Local::<Uint32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u32>()),
        ArrayBufferView::ByteLength(Local::<Uint32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Uint32Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Uint32Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint32Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u32)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u32;
    }
    ObjectWithExternalArrayTestHelper_u32(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint32Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Uint32Array_ptr(Local::<Uint32Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u16_Uint16Array_ArrayBuffer(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u16>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint16Array::New(
        Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab),
        2 * size_of::<u16>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint16Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u16>(),
        ArrayBufferView::ByteOffset(Local::<Uint16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u16>()),
        ArrayBufferView::ByteLength(Local::<Uint16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Uint16Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        false,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Uint16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint16Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u16)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u16;
    }
    ObjectWithExternalArrayTestHelper_u16(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint16Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Uint16Array_ptr(Local::<Uint16Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TypedArrayTestHelper_u16_Uint16Array_9de9(array_type: ExternalArrayType, low: isize, high: isize) {
    let kElementCount: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        (kElementCount.wrapping_add(2) as usize).wrapping_mul(size_of::<u16>()),
        backing_store_initialization_mode::kZeroInitialized,
    );
    let ta = Uint16Array::New(
        Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab),
        2 * size_of::<u16>(),
        kElementCount as usize,
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint16Array>(ta),
    );
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kElementCount,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_usize_usize(
        2 * size_of::<u16>(),
        ArrayBufferView::ByteOffset(Local::<Uint16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 * sizeof(ElementType) == ta->ByteOffset()");
    let _cmp = CmpEQImpl_usize_usize(
        (kElementCount as usize).wrapping_mul(size_of::<u16>()),
        ArrayBufferView::ByteLength(Local::<Uint16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"kElementCount * sizeof(ElementType) == ta->ByteLength()");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<Uint16Array>::op_arrow(
                &raw const ta
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = CmpEQImpl_bool_bool(
        true,
        ArrayBufferBase::IsShared(Local::<ArrayBufferBase>::op_arrow(&ArrayBufferView::GetBuffer(
            Local::<Uint16Array>::op_arrow(&raw const ta) as *mut ArrayBufferView,
        ))),
    );
    rt::check!(
        _cmp,
        V8_Fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(Local::<Uint16Array>::op_arrow(
                &raw const ta
            ) as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = (BackingStore::Data(
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .op_arrow(),
    ) as *mut u16)
        .add(2);
    for i in 0..kElementCount {
        *data.offset(i as isize) = i as u16;
    }
    ObjectWithExternalArrayTestHelper_u16(
        LocalContext::isolate(env),
        LocalContext::local(env),
        Local::<TypedArray>::new_T_373::<Uint16Array>(ta),
        kElementCount,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::OpenDirectHandle_Uint16Array_ptr(Local::<Uint16Array>::op_deref(&raw const ta), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_ta.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_ta->is_backed_by_rab()"
    );
}

pub unsafe fn TestUint8Array() { TypedArrayTestHelper_u8_Uint8Array_ArrayBuffer(kExternalUint8Array, 0, 0xFF); }

pub static register_Uint8Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Uint8Array() {
    RegisterThreadedTest::ctor(register_Uint8Array.p(), Some(TestUint8Array), c"Uint8Array".as_ptr());
}

pub static register_test_Uint8Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Uint8Array() {
    CcTest::ctor(
        register_test_Uint8Array.p(),
        Some(TestUint8Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Uint8Array.p());
}

pub unsafe fn TestInt8Array() {
    TypedArrayTestHelper_i8_Int8Array_ArrayBuffer(kExternalInt8Array, 0x80i32.wrapping_neg() as isize, 0x7F);
}

pub static register_Int8Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Int8Array() {
    RegisterThreadedTest::ctor(register_Int8Array.p(), Some(TestInt8Array), c"Int8Array".as_ptr());
}

pub static register_test_Int8Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Int8Array() {
    CcTest::ctor(
        register_test_Int8Array.p(),
        Some(TestInt8Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Int8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Int8Array.p());
}

pub unsafe fn TestUint16Array() { TypedArrayTestHelper_u16_Uint16Array_ArrayBuffer(kExternalUint16Array, 0, 0xFFFF); }

pub static register_Uint16Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Uint16Array() {
    RegisterThreadedTest::ctor(register_Uint16Array.p(), Some(TestUint16Array), c"Uint16Array".as_ptr());
}

pub static register_test_Uint16Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Uint16Array() {
    CcTest::ctor(
        register_test_Uint16Array.p(),
        Some(TestUint16Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Uint16Array.p());
}

pub unsafe fn TestInt16Array() {
    TypedArrayTestHelper_i16_Int16Array_ArrayBuffer(kExternalInt16Array, 0x8000i32.wrapping_neg() as isize, 0x7FFF);
}

pub static register_Int16Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Int16Array() {
    RegisterThreadedTest::ctor(register_Int16Array.p(), Some(TestInt16Array), c"Int16Array".as_ptr());
}

pub static register_test_Int16Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Int16Array() {
    CcTest::ctor(
        register_test_Int16Array.p(),
        Some(TestInt16Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Int16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Int16Array.p());
}

pub unsafe fn TestUint32Array() {
    TypedArrayTestHelper_u32_Uint32Array_ArrayBuffer(kExternalUint32Array, 0, (2147483647u32 * 2 + 1) as isize);
}

pub static register_Uint32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Uint32Array() {
    RegisterThreadedTest::ctor(register_Uint32Array.p(), Some(TestUint32Array), c"Uint32Array".as_ptr());
}

pub static register_test_Uint32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Uint32Array() {
    CcTest::ctor(
        register_test_Uint32Array.p(),
        Some(TestUint32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Uint32Array.p());
}

pub unsafe fn TestInt32Array() {
    TypedArrayTestHelper_i32_Int32Array_ArrayBuffer(
        kExternalInt32Array,
        (-2147483647i32).wrapping_sub(1) as isize,
        2147483647,
    );
}

pub static register_Int32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Int32Array() {
    RegisterThreadedTest::ctor(register_Int32Array.p(), Some(TestInt32Array), c"Int32Array".as_ptr());
}

pub static register_test_Int32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Int32Array() {
    CcTest::ctor(
        register_test_Int32Array.p(),
        Some(TestInt32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Int32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Int32Array.p());
}

pub unsafe fn TestFloat32Array() {
    TypedArrayTestHelper_f32_Float32Array_ArrayBuffer(kExternalFloat32Array, -500, 500);
}

pub static register_Float32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Float32Array() {
    RegisterThreadedTest::ctor(register_Float32Array.p(), Some(TestFloat32Array), c"Float32Array".as_ptr());
}

pub static register_test_Float32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Float32Array() {
    CcTest::ctor(
        register_test_Float32Array.p(),
        Some(TestFloat32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Float32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Float32Array.p());
}

pub unsafe fn TestFloat64Array() {
    TypedArrayTestHelper_f64_Float64Array_ArrayBuffer(kExternalFloat64Array, -500, 500);
}

pub static register_Float64Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Float64Array() {
    RegisterThreadedTest::ctor(register_Float64Array.p(), Some(TestFloat64Array), c"Float64Array".as_ptr());
}

pub static register_test_Float64Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Float64Array() {
    CcTest::ctor(
        register_test_Float64Array.p(),
        Some(TestFloat64Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Float64Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Float64Array.p());
}

pub unsafe fn TestUint8ClampedArray() {
    TypedArrayTestHelper_u8_Uint8ClampedArray_ArrayBuffer(kExternalUint8ClampedArray, 0, 0xFF);
}

pub static register_Uint8ClampedArray: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Uint8ClampedArray() {
    RegisterThreadedTest::ctor(
        register_Uint8ClampedArray.p(),
        Some(TestUint8ClampedArray),
        c"Uint8ClampedArray".as_ptr(),
    );
}

pub static register_test_Uint8ClampedArray: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Uint8ClampedArray() {
    CcTest::ctor(
        register_test_Uint8ClampedArray.p(),
        Some(TestUint8ClampedArray),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"Uint8ClampedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_Uint8ClampedArray.p());
}

pub unsafe fn TestDataView() {
    let kSize: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(
        isolate,
        2i32.wrapping_add(kSize) as usize,
        backing_store_initialization_mode::kZeroInitialized,
    );
    let dv = DataView::New(Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(ab), 2, kSize as usize);
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<DataView>(dv),
    );
    let _cmp = CmpEQImpl_usize(
        2,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == dv->ByteOffset()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kSize,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const dv) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kSize == static_cast<int>(dv->ByteLength())");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<DataView>::op_arrow(
                &raw const dv
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), dv->GetBuffer()).FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<ArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(
                Local::<DataView>::op_arrow(&raw const dv) as *mut ArrayBufferView
            ))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), dv->Buffer()).FromJust()"
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_dv = Utils::OpenDirectHandle_DataView_ptr(Local::<DataView>::op_deref(&raw const dv), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_dv.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_dv->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_dv.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_dv->is_backed_by_rab()"
    );
}

pub static register_DataView: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_DataView() {
    RegisterThreadedTest::ctor(register_DataView.p(), Some(TestDataView), c"DataView".as_ptr());
}

pub static register_test_DataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_DataView() {
    CcTest::ctor(
        register_test_DataView.p(),
        Some(TestDataView),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"DataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DataView.p());
}

pub unsafe fn TestSharedUint8Array() {
    TypedArrayTestHelper_u8_Uint8Array_SharedArrayBuffer(kExternalUint8Array, 0, 0xFF);
}

pub static register_SharedUint8Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedUint8Array() {
    RegisterThreadedTest::ctor(register_SharedUint8Array.p(), Some(TestSharedUint8Array), c"SharedUint8Array".as_ptr());
}

pub static register_test_SharedUint8Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedUint8Array() {
    CcTest::ctor(
        register_test_SharedUint8Array.p(),
        Some(TestSharedUint8Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedUint8Array.p());
}

pub unsafe fn TestSharedInt8Array() {
    TypedArrayTestHelper_i8_Int8Array_SharedArrayBuffer(kExternalInt8Array, 0x80i32.wrapping_neg() as isize, 0x7F);
}

pub static register_SharedInt8Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedInt8Array() {
    RegisterThreadedTest::ctor(register_SharedInt8Array.p(), Some(TestSharedInt8Array), c"SharedInt8Array".as_ptr());
}

pub static register_test_SharedInt8Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedInt8Array() {
    CcTest::ctor(
        register_test_SharedInt8Array.p(),
        Some(TestSharedInt8Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedInt8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedInt8Array.p());
}

pub unsafe fn TestSharedUint16Array() { TypedArrayTestHelper_u16_Uint16Array_9de9(kExternalUint16Array, 0, 0xFFFF); }

pub static register_SharedUint16Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedUint16Array() {
    RegisterThreadedTest::ctor(
        register_SharedUint16Array.p(),
        Some(TestSharedUint16Array),
        c"SharedUint16Array".as_ptr(),
    );
}

pub static register_test_SharedUint16Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedUint16Array() {
    CcTest::ctor(
        register_test_SharedUint16Array.p(),
        Some(TestSharedUint16Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedUint16Array.p());
}

pub unsafe fn TestSharedInt16Array() {
    TypedArrayTestHelper_i16_Int16Array_SharedArrayBuffer(
        kExternalInt16Array,
        0x8000i32.wrapping_neg() as isize,
        0x7FFF,
    );
}

pub static register_SharedInt16Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedInt16Array() {
    RegisterThreadedTest::ctor(register_SharedInt16Array.p(), Some(TestSharedInt16Array), c"SharedInt16Array".as_ptr());
}

pub static register_test_SharedInt16Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedInt16Array() {
    CcTest::ctor(
        register_test_SharedInt16Array.p(),
        Some(TestSharedInt16Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedInt16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedInt16Array.p());
}

pub unsafe fn TestSharedUint32Array() {
    TypedArrayTestHelper_u32_Uint32Array_0a9e(kExternalUint32Array, 0, (2147483647u32 * 2 + 1) as isize);
}

pub static register_SharedUint32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedUint32Array() {
    RegisterThreadedTest::ctor(
        register_SharedUint32Array.p(),
        Some(TestSharedUint32Array),
        c"SharedUint32Array".as_ptr(),
    );
}

pub static register_test_SharedUint32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedUint32Array() {
    CcTest::ctor(
        register_test_SharedUint32Array.p(),
        Some(TestSharedUint32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedUint32Array.p());
}

pub unsafe fn TestSharedInt32Array() {
    TypedArrayTestHelper_i32_Int32Array_SharedArrayBuffer(
        kExternalInt32Array,
        (-2147483647i32).wrapping_sub(1) as isize,
        2147483647,
    );
}

pub static register_SharedInt32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedInt32Array() {
    RegisterThreadedTest::ctor(register_SharedInt32Array.p(), Some(TestSharedInt32Array), c"SharedInt32Array".as_ptr());
}

pub static register_test_SharedInt32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedInt32Array() {
    CcTest::ctor(
        register_test_SharedInt32Array.p(),
        Some(TestSharedInt32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedInt32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedInt32Array.p());
}

pub unsafe fn TestSharedFloat32Array() { TypedArrayTestHelper_f32_Float32Array_3967(kExternalFloat32Array, -500, 500); }

pub static register_SharedFloat32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedFloat32Array() {
    RegisterThreadedTest::ctor(
        register_SharedFloat32Array.p(),
        Some(TestSharedFloat32Array),
        c"SharedFloat32Array".as_ptr(),
    );
}

pub static register_test_SharedFloat32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedFloat32Array() {
    CcTest::ctor(
        register_test_SharedFloat32Array.p(),
        Some(TestSharedFloat32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedFloat32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedFloat32Array.p());
}

pub unsafe fn TestSharedFloat64Array() { TypedArrayTestHelper_f64_Float64Array_a566(kExternalFloat64Array, -500, 500); }

pub static register_SharedFloat64Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedFloat64Array() {
    RegisterThreadedTest::ctor(
        register_SharedFloat64Array.p(),
        Some(TestSharedFloat64Array),
        c"SharedFloat64Array".as_ptr(),
    );
}

pub static register_test_SharedFloat64Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedFloat64Array() {
    CcTest::ctor(
        register_test_SharedFloat64Array.p(),
        Some(TestSharedFloat64Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedFloat64Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedFloat64Array.p());
}

pub unsafe fn TestSharedUint8ClampedArray() { TypedArrayTestHelper_u8_1f1f(kExternalUint8ClampedArray, 0, 0xFF); }

pub static register_SharedUint8ClampedArray: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedUint8ClampedArray() {
    RegisterThreadedTest::ctor(
        register_SharedUint8ClampedArray.p(),
        Some(TestSharedUint8ClampedArray),
        c"SharedUint8ClampedArray".as_ptr(),
    );
}

pub static register_test_SharedUint8ClampedArray: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedUint8ClampedArray() {
    CcTest::ctor(
        register_test_SharedUint8ClampedArray.p(),
        Some(TestSharedUint8ClampedArray),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedUint8ClampedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedUint8ClampedArray.p());
}

pub unsafe fn TestSharedDataView() {
    let kSize: i32 = 50;
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(
        isolate,
        2i32.wrapping_add(kSize) as usize,
        backing_store_initialization_mode::kZeroInitialized,
    );
    let dv = DataView::New(Local::<ArrayBufferBase>::new_T_373::<SharedArrayBuffer>(ab), 2, kSize as usize);
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<DataView>(dv),
    );
    let _cmp = CmpEQImpl_usize(
        2,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2u == dv->ByteOffset()");
    let _cmp = base_CmpEQImpl_T_T_424_52daf(
        kSize,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const dv) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"kSize == static_cast<int>(dv->ByteLength())");
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBufferBase>(ArrayBufferView::GetBuffer(Local::<DataView>::op_arrow(
                &raw const dv
            )
                as *mut ArrayBufferView))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), dv->GetBuffer()).FromJust()"
    );
    rt::check!(
        Maybe::<bool>::v8_FromJust_d919d(&mut Value::Equals(
            Local::<SharedArrayBuffer>::op_arrow(&raw const ab) as *const Value,
            LocalContext::local(env),
            Local::<Value>::new_T_373::<ArrayBuffer>(ArrayBufferView::Buffer(
                Local::<DataView>::op_arrow(&raw const dv) as *mut ArrayBufferView
            ))
        )),
        V8_Fatal,
        c"ab->Equals(env.local(), dv->Buffer()).FromJust()"
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_dv = Utils::OpenDirectHandle_DataView_ptr(Local::<DataView>::op_deref(&raw const dv), false);
    rt::check!(
        !JSArrayBufferView::is_length_tracking(
            i_dv.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_dv->is_length_tracking()"
    );
    rt::check!(
        !JSArrayBufferView::is_backed_by_rab(
            i_dv.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const JSArrayBufferView
        ),
        V8_Fatal,
        c"!i_dv->is_backed_by_rab()"
    );
}

pub static register_SharedDataView: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedDataView() {
    RegisterThreadedTest::ctor(register_SharedDataView.p(), Some(TestSharedDataView), c"SharedDataView".as_ptr());
}

pub static register_test_SharedDataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedDataView() {
    CcTest::ctor(
        register_test_SharedDataView.p(),
        Some(TestSharedDataView),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"SharedDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_SharedDataView.p());
}

pub unsafe fn TestIsUint8Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Uint8Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::IsUint8Array(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsUint8Array()");
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint8Array>(result.v8_As_const_432_fa655::<Uint8Array>()),
    );
}

pub static register_IsUint8Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsUint8Array() {
    RegisterThreadedTest::ctor(register_IsUint8Array.p(), Some(TestIsUint8Array), c"IsUint8Array".as_ptr());
}

pub static register_test_IsUint8Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsUint8Array() {
    CcTest::ctor(
        register_test_IsUint8Array.p(),
        Some(TestIsUint8Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsUint8Array.p());
}

pub unsafe fn TestIsInt8Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Int8Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::IsInt8Array(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsInt8Array()");
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int8Array>(result.v8_As_const_432_fa655::<Int8Array>()),
    );
}

pub static register_IsInt8Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsInt8Array() {
    RegisterThreadedTest::ctor(register_IsInt8Array.p(), Some(TestIsInt8Array), c"IsInt8Array".as_ptr());
}

pub static register_test_IsInt8Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsInt8Array() {
    CcTest::ctor(
        register_test_IsInt8Array.p(),
        Some(TestIsInt8Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsInt8Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsInt8Array.p());
}

pub unsafe fn TestIsUint16Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Uint16Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::IsUint16Array(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsUint16Array()");
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint16Array>(result.v8_As_const_432_fa655::<Uint16Array>()),
    );
}

pub static register_IsUint16Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsUint16Array() {
    RegisterThreadedTest::ctor(register_IsUint16Array.p(), Some(TestIsUint16Array), c"IsUint16Array".as_ptr());
}

pub static register_test_IsUint16Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsUint16Array() {
    CcTest::ctor(
        register_test_IsUint16Array.p(),
        Some(TestIsUint16Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsUint16Array.p());
}

pub unsafe fn TestIsInt16Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Int16Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::IsInt16Array(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsInt16Array()");
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int16Array>(result.v8_As_const_432_fa655::<Int16Array>()),
    );
}

pub static register_IsInt16Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsInt16Array() {
    RegisterThreadedTest::ctor(register_IsInt16Array.p(), Some(TestIsInt16Array), c"IsInt16Array".as_ptr());
}

pub static register_test_IsInt16Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsInt16Array() {
    CcTest::ctor(
        register_test_IsInt16Array.p(),
        Some(TestIsInt16Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsInt16Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsInt16Array.p());
}

pub unsafe fn TestIsUint32Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Uint32Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::IsUint32Array(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsUint32Array()");
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint32Array>(result.v8_As_const_432_fa655::<Uint32Array>()),
    );
}

pub static register_IsUint32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsUint32Array() {
    RegisterThreadedTest::ctor(register_IsUint32Array.p(), Some(TestIsUint32Array), c"IsUint32Array".as_ptr());
}

pub static register_test_IsUint32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsUint32Array() {
    CcTest::ctor(
        register_test_IsUint32Array.p(),
        Some(TestIsUint32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsUint32Array.p());
}

pub unsafe fn TestIsInt32Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Int32Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::IsInt32Array(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsInt32Array()");
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Int32Array>(result.v8_As_const_432_fa655::<Int32Array>()),
    );
}

pub static register_IsInt32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsInt32Array() {
    RegisterThreadedTest::ctor(register_IsInt32Array.p(), Some(TestIsInt32Array), c"IsInt32Array".as_ptr());
}

pub static register_test_IsInt32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsInt32Array() {
    CcTest::ctor(
        register_test_IsInt32Array.p(),
        Some(TestIsInt32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsInt32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsInt32Array.p());
}

pub unsafe fn TestIsFloat32Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Float32Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(
        Value::IsFloat32Array(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsFloat32Array()"
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Float32Array>(result.v8_As_const_432_fa655::<Float32Array>()),
    );
}

pub static register_IsFloat32Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsFloat32Array() {
    RegisterThreadedTest::ctor(register_IsFloat32Array.p(), Some(TestIsFloat32Array), c"IsFloat32Array".as_ptr());
}

pub static register_test_IsFloat32Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsFloat32Array() {
    CcTest::ctor(
        register_test_IsFloat32Array.p(),
        Some(TestIsFloat32Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsFloat32Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsFloat32Array.p());
}

pub unsafe fn TestIsFloat64Array() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Float64Array(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(
        Value::IsFloat64Array(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsFloat64Array()"
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Float64Array>(result.v8_As_const_432_fa655::<Float64Array>()),
    );
}

pub static register_IsFloat64Array: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsFloat64Array() {
    RegisterThreadedTest::ctor(register_IsFloat64Array.p(), Some(TestIsFloat64Array), c"IsFloat64Array".as_ptr());
}

pub static register_test_IsFloat64Array: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsFloat64Array() {
    CcTest::ctor(
        register_test_IsFloat64Array.p(),
        Some(TestIsFloat64Array),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsFloat64Array".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsFloat64Array.p());
}

pub unsafe fn TestIsUint8ClampedArray() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new Uint8ClampedArray(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(
        Value::IsUint8ClampedArray(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsUint8ClampedArray()"
    );
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<Uint8ClampedArray>(result.v8_As_const_432_fa655::<Uint8ClampedArray>()),
    );
}

pub static register_IsUint8ClampedArray: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsUint8ClampedArray() {
    RegisterThreadedTest::ctor(
        register_IsUint8ClampedArray.p(),
        Some(TestIsUint8ClampedArray),
        c"IsUint8ClampedArray".as_ptr(),
    );
}

pub static register_test_IsUint8ClampedArray: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsUint8ClampedArray() {
    CcTest::ctor(
        register_test_IsUint8ClampedArray.p(),
        Some(TestIsUint8ClampedArray),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsUint8ClampedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsUint8ClampedArray.p());
}

pub unsafe fn TestIsDataView() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = CompileRun(c"var ab = new ArrayBuffer(128);new DataView(ab)".as_ptr());
    rt::check!(
        Value::IsArrayBufferView(Local::<Value>::op_arrow(&raw const result)),
        V8_Fatal,
        c"result->IsArrayBufferView()"
    );
    rt::check!(Value::IsDataView(Local::<Value>::op_arrow(&raw const result)), V8_Fatal, c"result->IsDataView()");
    CheckInternalFieldsAreZero::<ArrayBufferView, { ArrayBufferView::kInternalFieldCount }>(
        Local::<ArrayBufferView>::new_T_373::<DataView>(result.v8_As_const_432_fa655::<DataView>()),
    );
}

pub static register_IsDataView: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_IsDataView() {
    RegisterThreadedTest::ctor(register_IsDataView.p(), Some(TestIsDataView), c"IsDataView".as_ptr());
}

pub static register_test_IsDataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_IsDataView() {
    CcTest::ctor(
        register_test_IsDataView.p(),
        Some(TestIsDataView),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"IsDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_IsDataView.p());
}

pub unsafe fn TestInternalFieldsOnTypedArray() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    let buffer = ArrayBuffer::New_usize(isolate, 1, backing_store_initialization_mode::kZeroInitialized);
    let array = Uint8Array::New(Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(buffer), 0, 1);
    for i in 0..ArrayBufferView::kInternalFieldCount {
        let _cmp = CmpEQImpl_void_ptr_void_ptr(
            std::ptr::null_mut::<rt::c_void>(),
            crate::include::v8_object::Object::GetAlignedPointerFromInternalField(
                Local::<Uint8Array>::op_arrow(&raw const array) as *mut crate::include::v8_object::Object,
                i,
                kEmbedderDataTypeTagDefault,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<void*>(nullptr) == array->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)");
    }
}

pub static register_test_InternalFieldsOnTypedArray: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InternalFieldsOnTypedArray() {
    CcTest::ctor(
        register_test_InternalFieldsOnTypedArray.p(),
        Some(TestInternalFieldsOnTypedArray),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"InternalFieldsOnTypedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InternalFieldsOnTypedArray.p());
}

pub unsafe fn TestInternalFieldsOnDataView() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    let buffer = ArrayBuffer::New_usize(isolate, 1, backing_store_initialization_mode::kZeroInitialized);
    let array = DataView::New(Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(buffer), 0, 1);
    for i in 0..ArrayBufferView::kInternalFieldCount {
        let _cmp = CmpEQImpl_void_ptr_void_ptr(
            std::ptr::null_mut::<rt::c_void>(),
            crate::include::v8_object::Object::GetAlignedPointerFromInternalField(
                Local::<DataView>::op_arrow(&raw const array) as *mut crate::include::v8_object::Object,
                i,
                kEmbedderDataTypeTagDefault,
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"static_cast<void*>(nullptr) == array->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)");
    }
}

pub static register_test_InternalFieldsOnDataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_InternalFieldsOnDataView() {
    CcTest::ctor(
        register_test_InternalFieldsOnDataView.p(),
        Some(TestInternalFieldsOnDataView),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"InternalFieldsOnDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_InternalFieldsOnDataView.p());
}

pub unsafe fn TestDetachedArrayBufferViewsPretendOffsetAndLengthAreZero() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    let buffer = Local::<ArrayBuffer>::v8_Cast_T_416_d5435::<Value>(CompileRun(
        c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); ab".as_ptr(),
    ));
    let fixed_length_ta = Uint16Array::New(Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(buffer), 2, 1);
    // Length-tracking TypedArrays cannot (yet) be constructed via the API.
    let length_tracking_ta =
        Local::<Uint16Array>::v8_Cast_T_416_d5435::<Value>(CompileRun(c"new Uint16Array(ab, 2)".as_ptr()));
    // RAB/GSAB-backed DataViews cannot (yet) be constructed via the API.
    let fixed_length_dv =
        Local::<DataView>::v8_Cast_T_416_d5435::<Value>(CompileRun(c"new DataView(ab, 1, 1)".as_ptr()));
    let length_tracking_dv =
        Local::<DataView>::v8_Cast_T_416_d5435::<Value>(CompileRun(c"new DataView(ab, 1)".as_ptr()));
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferView::ByteOffset(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == fixed_length_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferView::ByteOffset(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == length_tracking_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == fixed_length_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == length_tracking_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferView::ByteLength(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == fixed_length_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        98,
        ArrayBufferView::ByteLength(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"98 == length_tracking_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == fixed_length_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        99,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"99 == length_tracking_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == fixed_length_ta->Length()");
    let _cmp = CmpEQImpl_i32_usize(
        49,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"49 == length_tracking_ta->Length()");
    ArrayBuffer::Detach_Local_Value(Local::<ArrayBuffer>::op_arrow(&raw const buffer), Local::<Value>::new()).Check();
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_ta->Length()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_ta->Length()");
}

pub static register_test_DetachedArrayBufferViewsPretendOffsetAndLengthAreZero: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_DetachedArrayBufferViewsPretendOffsetAndLengthAreZero() {
    CcTest::ctor(
        register_test_DetachedArrayBufferViewsPretendOffsetAndLengthAreZero.p(),
        Some(TestDetachedArrayBufferViewsPretendOffsetAndLengthAreZero),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"DetachedArrayBufferViewsPretendOffsetAndLengthAreZero".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_DetachedArrayBufferViewsPretendOffsetAndLengthAreZero.p());
}

pub unsafe fn TestOutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero() {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = LocalContext::local(env);
    rt::local!(context_scope, Context_Scope);
    Context_Scope::ctor(context_scope, context);
    let _context_scope = rt::guard(context_scope);
    let buffer = Local::<ArrayBuffer>::v8_Cast_T_416_d5435::<Value>(CompileRun(
        c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); ab".as_ptr(),
    ));
    let fixed_length_ta = Uint16Array::New(Local::<ArrayBufferBase>::new_T_373::<ArrayBuffer>(buffer), 2, 1);
    // Length-tracking TypedArrays cannot (yet) be constructed via the API.
    let length_tracking_ta =
        Local::<Uint16Array>::v8_Cast_T_416_d5435::<Value>(CompileRun(c"new Uint16Array(ab, 2)".as_ptr()));
    // RAB/GSAB-backed DataViews cannot (yet) be constructed via the API.
    let fixed_length_dv =
        Local::<DataView>::v8_Cast_T_416_d5435::<Value>(CompileRun(c"new DataView(ab, 1, 1)".as_ptr()));
    let length_tracking_dv =
        Local::<DataView>::v8_Cast_T_416_d5435::<Value>(CompileRun(c"new DataView(ab, 1)".as_ptr()));
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferView::ByteOffset(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == fixed_length_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferView::ByteOffset(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == length_tracking_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == fixed_length_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == length_tracking_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferView::ByteLength(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == fixed_length_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        98,
        ArrayBufferView::ByteLength(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"98 == length_tracking_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == fixed_length_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        99,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"99 == length_tracking_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        1,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == fixed_length_ta->Length()");
    let _cmp = CmpEQImpl_i32_usize(
        49,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"49 == length_tracking_ta->Length()");
    CompileRun(c"ab.resize(0)".as_ptr());
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_ta->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteOffset(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(
            Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut ArrayBufferView
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_ta->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const fixed_length_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferView::ByteLength(Local::<DataView>::op_arrow(&raw const length_tracking_dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_dv->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const fixed_length_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == fixed_length_ta->Length()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        TypedArray::Length(Local::<Uint16Array>::op_arrow(&raw const length_tracking_ta) as *mut TypedArray),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == length_tracking_ta->Length()");
}

pub static register_test_OutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_OutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero() {
    CcTest::ctor(
        register_test_OutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero.p(),
        Some(TestOutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero.p());
}

pub unsafe fn TestOnHeapHasBuffer(array_name: *const i8, elem_size: usize) {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(source, __Cr_array_b7f31<i8, 128>);
    // Test on-heap sizes.
    let mut size: usize = 0;
    while size <= JSTypedArray::kMaxSizeInHeap {
        let length: usize = rt::div(size, elem_size);
        SNPrintF(
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<128>(source),
            c"new %sArray(%zu)".as_ptr(),
            rt::va!(array_name, length),
        );
        let typed_array =
            Local::<TypedArray>::v8_Cast_T_416_d5435::<Value>(CompileRun(__Cr_array_b7f31::<i8, 128>::data(source)));
        let _cmp =
            CmpEQImpl_usize_usize(length, TypedArray::Length(Local::<TypedArray>::op_arrow(&raw const typed_array)));
        rt::check!(_cmp, V8_Fatal, c"length == typed_array->Length()");
        // Should not (yet) have a buffer.
        rt::check!(
            !ArrayBufferView::HasBuffer(Local::<TypedArray>::op_arrow(&raw const typed_array) as *const ArrayBufferView),
            V8_Fatal,
            c"!typed_array->HasBuffer()"
        );
        // Get the buffer and check its length.
        let i_typed_array =
            Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const typed_array), false);
        let i_array_buffer1 = JSTypedArray::GetBuffer(
            i_typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            LocalContext::i_isolate(env),
        );
        let _cmp = CmpEQImpl_usize_usize(
            size,
            JSArrayBuffer::byte_length(i_array_buffer1.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"size == i_array_buffer1->byte_length()");
        rt::check!(
            ArrayBufferView::HasBuffer(Local::<TypedArray>::op_arrow(&raw const typed_array) as *const ArrayBufferView),
            V8_Fatal,
            c"typed_array->HasBuffer()"
        );
        // Should have the same buffer each time.
        let i_array_buffer2 = JSTypedArray::GetBuffer(
            i_typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            LocalContext::i_isolate(env),
        );
        rt::check!(
            i_array_buffer1.base.is_identical_to(i_array_buffer2.base),
            V8_Fatal,
            c"i_array_buffer1.is_identical_to(i_array_buffer2)"
        );
        size = size.wrapping_add(elem_size);
    }
}

pub unsafe fn TestOffHeapHasBuffer(array_name: *const i8, elem_size: usize) {
    rt::local!(env, LocalContext);
    LocalContext::ctor(
        env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local::<ObjectTemplate>::new(),
        Local::<Value>::new(),
    );
    let _env = rt::guard(env);
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(source, __Cr_array_b7f31<i8, 128>);
    // Test off-heap sizes.
    let mut size = JSTypedArray::kMaxSizeInHeap;
    for _ in 0..3i32 {
        let length: usize = 1usize.wrapping_add(rt::div(size, elem_size));
        SNPrintF(
            __Cr_span_af3c9::<i8, *mut i8>::__Cr_new_T_456_04e8d::<128>(source),
            c"new %sArray(%zu)".as_ptr(),
            rt::va!(array_name, length),
        );
        let typed_array =
            Local::<TypedArray>::v8_Cast_T_416_d5435::<Value>(CompileRun(__Cr_array_b7f31::<i8, 128>::data(source)));
        let _cmp =
            CmpEQImpl_usize_usize(length, TypedArray::Length(Local::<TypedArray>::op_arrow(&raw const typed_array)));
        rt::check!(_cmp, V8_Fatal, c"length == typed_array->Length()");
        // Should already have a buffer.
        rt::check!(
            ArrayBufferView::HasBuffer(Local::<TypedArray>::op_arrow(&raw const typed_array) as *const ArrayBufferView),
            V8_Fatal,
            c"typed_array->HasBuffer()"
        );
        // Get the buffer and check its length.
        let i_typed_array =
            Utils::OpenDirectHandle_TypedArray_ptr(Local::<TypedArray>::op_deref(&raw const typed_array), false);
        let i_array_buffer1 = JSTypedArray::GetBuffer(
            i_typed_array.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            LocalContext::i_isolate(env),
        );
        let _cmp = CmpEQImpl_usize_usize(
            length.wrapping_mul(elem_size),
            JSArrayBuffer::byte_length(i_array_buffer1.internal_op_arrow_const_e867b().op_arrow()),
        );
        rt::check!(_cmp, V8_Fatal, c"length * elem_size == i_array_buffer1->byte_length()");
        size = size.wrapping_mul(2);
    }
}

pub unsafe fn TestOffHeap_Uint8_HasBuffer() { TestOffHeapHasBuffer(c"Uint8".as_ptr(), 1); }

pub unsafe fn TestOnHeap_Uint8Array_HasBuffer() { TestOnHeapHasBuffer(c"Uint8".as_ptr(), 1); }

pub static register_test_OffHeap_Uint8_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Uint8_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Uint8_HasBuffer.p(),
        Some(TestOffHeap_Uint8_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Uint8_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Uint8_HasBuffer.p());
}

pub static register_test_OnHeap_Uint8Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Uint8Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Uint8Array_HasBuffer.p(),
        Some(TestOnHeap_Uint8Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Uint8Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Uint8Array_HasBuffer.p());
}

pub unsafe fn TestOffHeap_Int8_HasBuffer() { TestOffHeapHasBuffer(c"Int8".as_ptr(), 1); }

pub unsafe fn TestOnHeap_Int8Array_HasBuffer() { TestOnHeapHasBuffer(c"Int8".as_ptr(), 1); }

pub static register_test_OffHeap_Int8_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Int8_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Int8_HasBuffer.p(),
        Some(TestOffHeap_Int8_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Int8_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Int8_HasBuffer.p());
}

pub static register_test_OnHeap_Int8Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Int8Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Int8Array_HasBuffer.p(),
        Some(TestOnHeap_Int8Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Int8Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Int8Array_HasBuffer.p());
}

pub unsafe fn TestOffHeap_Uint16_HasBuffer() { TestOffHeapHasBuffer(c"Uint16".as_ptr(), 2); }

pub unsafe fn TestOnHeap_Uint16Array_HasBuffer() { TestOnHeapHasBuffer(c"Uint16".as_ptr(), 2); }

pub static register_test_OffHeap_Uint16_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Uint16_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Uint16_HasBuffer.p(),
        Some(TestOffHeap_Uint16_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Uint16_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Uint16_HasBuffer.p());
}

pub static register_test_OnHeap_Uint16Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Uint16Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Uint16Array_HasBuffer.p(),
        Some(TestOnHeap_Uint16Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Uint16Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Uint16Array_HasBuffer.p());
}

pub unsafe fn TestOffHeap_Int16_HasBuffer() { TestOffHeapHasBuffer(c"Int16".as_ptr(), 2); }

pub unsafe fn TestOnHeap_Int16Array_HasBuffer() { TestOnHeapHasBuffer(c"Int16".as_ptr(), 2); }

pub static register_test_OffHeap_Int16_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Int16_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Int16_HasBuffer.p(),
        Some(TestOffHeap_Int16_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Int16_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Int16_HasBuffer.p());
}

pub static register_test_OnHeap_Int16Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Int16Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Int16Array_HasBuffer.p(),
        Some(TestOnHeap_Int16Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Int16Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Int16Array_HasBuffer.p());
}

pub unsafe fn TestOffHeap_Uint32_HasBuffer() { TestOffHeapHasBuffer(c"Uint32".as_ptr(), 4); }

pub unsafe fn TestOnHeap_Uint32Array_HasBuffer() { TestOnHeapHasBuffer(c"Uint32".as_ptr(), 4); }

pub static register_test_OffHeap_Uint32_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Uint32_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Uint32_HasBuffer.p(),
        Some(TestOffHeap_Uint32_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Uint32_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Uint32_HasBuffer.p());
}

pub static register_test_OnHeap_Uint32Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Uint32Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Uint32Array_HasBuffer.p(),
        Some(TestOnHeap_Uint32Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Uint32Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Uint32Array_HasBuffer.p());
}

pub unsafe fn TestOffHeap_Int32_HasBuffer() { TestOffHeapHasBuffer(c"Int32".as_ptr(), 4); }

pub unsafe fn TestOnHeap_Int32Array_HasBuffer() { TestOnHeapHasBuffer(c"Int32".as_ptr(), 4); }

pub static register_test_OffHeap_Int32_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Int32_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Int32_HasBuffer.p(),
        Some(TestOffHeap_Int32_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Int32_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Int32_HasBuffer.p());
}

pub static register_test_OnHeap_Int32Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Int32Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Int32Array_HasBuffer.p(),
        Some(TestOnHeap_Int32Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Int32Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Int32Array_HasBuffer.p());
}

pub unsafe fn TestOffHeap_Float32_HasBuffer() { TestOffHeapHasBuffer(c"Float32".as_ptr(), 4); }

pub unsafe fn TestOnHeap_Float32Array_HasBuffer() { TestOnHeapHasBuffer(c"Float32".as_ptr(), 4); }

pub static register_test_OffHeap_Float32_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Float32_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Float32_HasBuffer.p(),
        Some(TestOffHeap_Float32_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Float32_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Float32_HasBuffer.p());
}

pub static register_test_OnHeap_Float32Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Float32Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Float32Array_HasBuffer.p(),
        Some(TestOnHeap_Float32Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Float32Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Float32Array_HasBuffer.p());
}

pub unsafe fn TestOffHeap_Float64_HasBuffer() { TestOffHeapHasBuffer(c"Float64".as_ptr(), 8); }

pub unsafe fn TestOnHeap_Float64Array_HasBuffer() { TestOnHeapHasBuffer(c"Float64".as_ptr(), 8); }

pub static register_test_OffHeap_Float64_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OffHeap_Float64_HasBuffer() {
    CcTest::ctor(
        register_test_OffHeap_Float64_HasBuffer.p(),
        Some(TestOffHeap_Float64_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OffHeap_Float64_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OffHeap_Float64_HasBuffer.p());
}

pub static register_test_OnHeap_Float64Array_HasBuffer: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_OnHeap_Float64Array_HasBuffer() {
    CcTest::ctor(
        register_test_OnHeap_Float64Array_HasBuffer.p(),
        Some(TestOnHeap_Float64Array_HasBuffer),
        c"../../test/cctest/test-api-typed-array.cc".as_ptr(),
        c"OnHeap_Float64Array_HasBuffer".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(register_test_OnHeap_Float64Array_HasBuffer.p());
}
