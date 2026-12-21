// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-typed-array.cc

use crate::include::v8_isolate;
use crate::include::v8_array_buffer::BackingStoreInitializationMode;
use crate::include::v8_local_handle::Local;
use crate::lib::array::array;
use crate::src::base::logging::check_eq;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::JSAny;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::{CcTest, LocalContext, RegisterThreadedTest, compile_run_str};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::test_api_typed_array::{
    object_with_external_array_test_helper_f32, object_with_external_array_test_helper_f64,
    object_with_external_array_test_helper_i16, object_with_external_array_test_helper_i32,
    object_with_external_array_test_helper_i8, object_with_external_array_test_helper_u16,
    object_with_external_array_test_helper_u32, object_with_external_array_test_helper_u8,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::check_internal_fields_are_zero;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_typed_array;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView, DataView, SharedArrayBuffer};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::ContextScope;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{HandleScope, New};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::EMBEDDER_DATA_TYPE_TAG_DEFAULT;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, TypedArray, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_value::Value;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::span::span;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::Utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check, check_eq_2, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strings::snprintf;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY,
    ExternalArrayType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer::Make_2;

pub unsafe fn check_element_value(
    isolate: Ptr<Isolate>,
    expected: i32,
    obj: DirectHandle<JSAny, Handle<JSAny>>,
    offset: i32,
) {
    let element = Object::get_element(isolate, obj, offset as u32).to_handle_checked_2().deref_object();
    check_eq!(expected, Smi::to_int(element), c"expected == i::Smi::ToInt(element)");
}

pub trait OpenDirectHandle<T>: Sized {
    unsafe fn open_direct_handle(that: Ptr<T>) -> DirectHandle<JSTypedArray>;
}

pub trait Make: Sized {
    unsafe fn make(
        v8_isolate: Ptr<v8_isolate::Isolate>,
        byte_length: usize,
        initialization_mode: BackingStoreInitializationMode,
    ) -> Local<Self>;
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper_f64<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<f64>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Float64Array::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<f64>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float64_array(ta),
    );
    check_eq!(element_count, ta.length() as i32, c"kElementCount == static_cast<int>(ta->Length())");
    check_eq!(2 * size_of::<f64>(), ta.byte_offset(), c"2 * sizeof(ElementType) == ta->ByteOffset()");
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<f64>()),
        ta.byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::<Value>::from_local_array_buffer_base(ta.get_buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(env.local(), Local::from_local_array_buffer(ta.buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<f64>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i as f64;
    }
    object_with_external_array_test_helper_f64(
        env.isolate(),
        env.local(),
        Local::from_local_float64_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_float64_array(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper_f32<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<f32>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Float32Array::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<f32>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float32_array(ta),
    );
    check_eq!(element_count, ta.length() as i32, c"kElementCount == static_cast<int>(ta->Length())");
    check_eq!(2 * size_of::<f32>(), ta.byte_offset(), c"2 * sizeof(ElementType) == ta->ByteOffset()");
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<f32>()),
        ta.byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::<Value>::from_local_array_buffer_base(ta.get_buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(env.local(), Local::from_local_array_buffer(ta.buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<f32>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i as f32;
    }
    object_with_external_array_test_helper_f32(
        env.isolate(),
        env.local(),
        Local::from_local_float32_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_float32_array(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper_i32<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<i32>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Int32Array::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<i32>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int32_array(ta),
    );
    check_eq!(element_count, ta.length() as i32, c"kElementCount == static_cast<int>(ta->Length())");
    check_eq!(2 * size_of::<i32>(), ta.byte_offset(), c"2 * sizeof(ElementType) == ta->ByteOffset()");
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<i32>()),
        ta.byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::<Value>::from_local_array_buffer_base(ta.get_buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(env.local(), Local::from_local_array_buffer(ta.buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<i32>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i;
    }
    object_with_external_array_test_helper_i32(
        env.isolate(),
        env.local(),
        Local::from_local_int32_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_int32_array(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper_i16<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<i16>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Int16Array::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<i16>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int16_array(ta),
    );
    check_eq!(element_count, ta.length() as i32, c"kElementCount == static_cast<int>(ta->Length())");
    check_eq!(2 * size_of::<i16>(), ta.byte_offset(), c"2 * sizeof(ElementType) == ta->ByteOffset()");
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<i16>()),
        ta.byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::<Value>::from_local_array_buffer_base(ta.get_buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(env.local(), Local::from_local_array_buffer(ta.buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<i16>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i as i16;
    }
    object_with_external_array_test_helper_i16(
        env.isolate(),
        env.local(),
        Local::from_local_int16_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_int16_array(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper_i8<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<i8>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Int8Array::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<i8>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int8_array(ta),
    );
    check_eq!(element_count, ta.length() as i32, c"kElementCount == static_cast<int>(ta->Length())");
    check_eq!(2 * size_of::<i8>(), ta.byte_offset(), c"2 * sizeof(ElementType) == ta->ByteOffset()");
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<i8>()),
        ta.byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::<Value>::from_local_array_buffer_base(ta.get_buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(env.local(), Local::from_local_array_buffer(ta.buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<i8>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i as i8;
    }
    object_with_external_array_test_helper_i8(
        env.isolate(),
        env.local(),
        Local::from_local_int8_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_int8_array(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper<TypedArray: Copy, ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    TypedArray: Make_2,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
    Local<ArrayBufferView>: test_api_array_buffer::New<TypedArray>,
    Local<v8_typed_array::TypedArray>: test_api_array_buffer::New<TypedArray>,
    Utils: OpenDirectHandle<TypedArray>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<u8>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = <TypedArray as Make_2>::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<u8>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        <Local<ArrayBufferView> as test_api_array_buffer::New<TypedArray>>::new(ta),
    );
    check_eq!(
        element_count,
        ta.arrow().cast::<v8_typed_array::TypedArray>().length() as i32,
        c"kElementCount == static_cast<int>(ta->Length())"
    );
    check_eq!(
        2 * size_of::<u8>(),
        ta.arrow().cast::<ArrayBufferView>().byte_offset(),
        c"2 * sizeof(ElementType) == ta->ByteOffset()"
    );
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<u8>()),
        ta.arrow().cast::<ArrayBufferView>().byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(
            env.local(),
            Local::<Value>::from_local_array_buffer_base(ta.arrow().cast::<ArrayBufferView>().get_buffer())
        ))
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.arrow().cast::<ArrayBufferView>().get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::from_local_array_buffer(ta.arrow().cast::<ArrayBufferView>().buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<u8>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i as u8;
    }
    object_with_external_array_test_helper_u8(
        env.isolate(),
        env.local(),
        <Local<v8_typed_array::TypedArray> as test_api_array_buffer::New<TypedArray>>::new(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = <Utils as OpenDirectHandle<TypedArray>>::open_direct_handle(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper_u32<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<u32>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Uint32Array::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<u32>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint32_array(ta),
    );
    check_eq!(element_count, ta.length() as i32, c"kElementCount == static_cast<int>(ta->Length())");
    check_eq!(2 * size_of::<u32>(), ta.byte_offset(), c"2 * sizeof(ElementType) == ta->ByteOffset()");
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<u32>()),
        ta.byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::<Value>::from_local_array_buffer_base(ta.get_buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(env.local(), Local::from_local_array_buffer(ta.buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<u32>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i as u32;
    }
    object_with_external_array_test_helper_u32(
        env.isolate(),
        env.local(),
        Local::from_local_uint32_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_uint32_array(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper_u16<ArrayBufferType: Copy, const N: bool>(
    array_type: ExternalArrayType,
    low: isize,
    high: isize,
) where
    ArrayBufferType: Make,
    Local<ArrayBufferBase>: New<ArrayBufferType>,
{
    let element_count: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = <ArrayBufferType as Make>::make(
        isolate,
        ((element_count + 2) as usize).wrapping_mul(size_of::<u16>()),
        BackingStoreInitializationMode::ZeroInitialized,
    );
    let ta = Uint16Array::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<u16>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint16_array(ta),
    );
    check_eq!(element_count, ta.length() as i32, c"kElementCount == static_cast<int>(ta->Length())");
    check_eq!(2 * size_of::<u16>(), ta.byte_offset(), c"2 * sizeof(ElementType) == ta->ByteOffset()");
    check_eq!(
        (element_count as usize).wrapping_mul(size_of::<u16>()),
        ta.byte_length(),
        c"kElementCount * sizeof(ElementType) == ta->ByteLength()"
    );
    check!(
        Ptr::to(
            &mut ab
                .arrow()
                .cast::<Value>()
                .equals(env.local(), Local::<Value>::from_local_array_buffer_base(ta.get_buffer()))
        )
        .from_just_move(),
        c"ab->Equals(env.local(), ta->GetBuffer()).FromJust()"
    );
    let _cmp = N == ta.get_buffer().is_shared();
    rt::check!(
        _cmp,
        v8_fatal,
        c"(std::is_same_v<ArrayBufferType, v8::SharedArrayBuffer>) == ta->GetBuffer()->IsShared()"
    );
    check!(
        Ptr::to(&mut ab.arrow().cast::<Value>().equals(env.local(), Local::from_local_array_buffer(ta.buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), ta->Buffer()).FromJust()"
    );
    let data = rt::scoped(ab.arrow().cast::<ArrayBufferBase>().get_backing_store()).0.data().cast::<u16>().add(2);
    for i in 0..element_count {
        *data.offset(i as isize).m() = i as u16;
    }
    object_with_external_array_test_helper_u16(
        env.isolate(),
        env.local(),
        Local::from_local_uint16_array(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = Utils::open_direct_handle_uint16_array(ta.deref());
    check!(!i_ta.is_length_tracking(), c"!i_ta->is_length_tracking()");
    check!(!i_ta.is_backed_by_rab(), c"!i_ta->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub unsafe fn test_uint8_array() {
    typed_array_test_helper::<Uint8Array, ArrayBuffer, false>(EXTERNAL_UINT8_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint8_array() {
    REGISTER_UINT8_ARRAY.p().construct(Some(test_uint8_array), c"Uint8Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_uint8_array() {
    REGISTER_TEST_UINT8_ARRAY.p().construct(
        Some(test_uint8_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Uint8Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT8_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_int8_array() { typed_array_test_helper_i8::<ArrayBuffer, false>(EXTERNAL_INT8_ARRAY, -0x80, 0x7F); }

#[cfg(feature = "cctest")]
pub static REGISTER_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_int8_array() {
    REGISTER_INT8_ARRAY.p().construct(Some(test_int8_array), c"Int8Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_int8_array() {
    REGISTER_TEST_INT8_ARRAY.p().construct(
        Some(test_int8_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Int8Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT8_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_uint16_array() {
    typed_array_test_helper_u16::<ArrayBuffer, false>(EXTERNAL_UINT16_ARRAY, 0, 0xFFFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint16_array() {
    REGISTER_UINT16_ARRAY.p().construct(Some(test_uint16_array), c"Uint16Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_uint16_array() {
    REGISTER_TEST_UINT16_ARRAY.p().construct(
        Some(test_uint16_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Uint16Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT16_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_int16_array() {
    typed_array_test_helper_i16::<ArrayBuffer, false>(EXTERNAL_INT16_ARRAY, -0x8000, 0x7FFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_int16_array() {
    REGISTER_INT16_ARRAY.p().construct(Some(test_int16_array), c"Int16Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_int16_array() {
    REGISTER_TEST_INT16_ARRAY.p().construct(
        Some(test_int16_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Int16Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT16_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_uint32_array() {
    typed_array_test_helper_u32::<ArrayBuffer, false>(EXTERNAL_UINT32_ARRAY, 0, (2147483647u32 * 2 + 1) as isize);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint32_array() {
    REGISTER_UINT32_ARRAY.p().construct(Some(test_uint32_array), c"Uint32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_uint32_array() {
    REGISTER_TEST_UINT32_ARRAY.p().construct(
        Some(test_uint32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Uint32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_int32_array() {
    typed_array_test_helper_i32::<ArrayBuffer, false>(EXTERNAL_INT32_ARRAY, (-2147483647i32 - 1) as isize, 2147483647);
}

#[cfg(feature = "cctest")]
pub static REGISTER_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_int32_array() {
    REGISTER_INT32_ARRAY.p().construct(Some(test_int32_array), c"Int32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_int32_array() {
    REGISTER_TEST_INT32_ARRAY.p().construct(
        Some(test_int32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Int32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_float32_array() {
    typed_array_test_helper_f32::<ArrayBuffer, false>(EXTERNAL_FLOAT32_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_float32_array() {
    REGISTER_FLOAT32_ARRAY.p().construct(Some(test_float32_array), c"Float32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_float32_array() {
    REGISTER_TEST_FLOAT32_ARRAY.p().construct(
        Some(test_float32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Float32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FLOAT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_float64_array() {
    typed_array_test_helper_f64::<ArrayBuffer, false>(EXTERNAL_FLOAT64_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_float64_array() {
    REGISTER_FLOAT64_ARRAY.p().construct(Some(test_float64_array), c"Float64Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_float64_array() {
    REGISTER_TEST_FLOAT64_ARRAY.p().construct(
        Some(test_float64_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Float64Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_FLOAT64_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_uint8_clamped_array() {
    typed_array_test_helper::<Uint8ClampedArray, ArrayBuffer, false>(EXTERNAL_UINT8_CLAMPED_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint8_clamped_array() {
    REGISTER_UINT8_CLAMPED_ARRAY.p().construct(Some(test_uint8_clamped_array), c"Uint8ClampedArray".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_uint8_clamped_array() {
    REGISTER_TEST_UINT8_CLAMPED_ARRAY.p().construct(
        Some(test_uint8_clamped_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"Uint8ClampedArray".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_UINT8_CLAMPED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_data_view() {
    let size: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, (2 + size) as usize, BackingStoreInitializationMode::ZeroInitialized);
    let dv = DataView::make(Local::from_local_array_buffer(ab), 2, size as usize);
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_data_view(dv),
    );
    check_eq!(2, dv.byte_offset(), c"2u == dv->ByteOffset()");
    check_eq!(size, dv.byte_length() as i32, c"kSize == static_cast<int>(dv->ByteLength())");
    check!(
        Ptr::to(&mut ab.equals(env.local(), Local::<Value>::from_local_array_buffer_base(dv.get_buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), dv->GetBuffer()).FromJust()"
    );
    check!(
        Ptr::to(&mut ab.equals(env.local(), Local::from_local_array_buffer(dv.buffer()))).from_just_move(),
        c"ab->Equals(env.local(), dv->Buffer()).FromJust()"
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_dv = Utils::open_direct_handle_data_view(dv.deref());
    check!(!i_dv.is_length_tracking(), c"!i_dv->is_length_tracking()");
    check!(!i_dv.is_backed_by_rab(), c"!i_dv->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_data_view() { REGISTER_DATA_VIEW.p().construct(Some(test_data_view), c"DataView".p()); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_data_view() {
    REGISTER_TEST_DATA_VIEW.p().construct(
        Some(test_data_view),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"DataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint8_array() {
    typed_array_test_helper::<Uint8Array, SharedArrayBuffer, true>(EXTERNAL_UINT8_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint8_array() {
    REGISTER_SHARED_UINT8_ARRAY.p().construct(Some(test_shared_uint8_array), c"SharedUint8Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_uint8_array() {
    REGISTER_TEST_SHARED_UINT8_ARRAY.p().construct(
        Some(test_shared_uint8_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedUint8Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT8_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_int8_array() {
    typed_array_test_helper_i8::<SharedArrayBuffer, true>(EXTERNAL_INT8_ARRAY, -0x80, 0x7F);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_int8_array() {
    REGISTER_SHARED_INT8_ARRAY.p().construct(Some(test_shared_int8_array), c"SharedInt8Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_int8_array() {
    REGISTER_TEST_SHARED_INT8_ARRAY.p().construct(
        Some(test_shared_int8_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedInt8Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_INT8_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint16_array() {
    typed_array_test_helper_u16::<SharedArrayBuffer, true>(EXTERNAL_UINT16_ARRAY, 0, 0xFFFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint16_array() {
    REGISTER_SHARED_UINT16_ARRAY.p().construct(Some(test_shared_uint16_array), c"SharedUint16Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_uint16_array() {
    REGISTER_TEST_SHARED_UINT16_ARRAY.p().construct(
        Some(test_shared_uint16_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedUint16Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT16_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_int16_array() {
    typed_array_test_helper_i16::<SharedArrayBuffer, true>(EXTERNAL_INT16_ARRAY, -0x8000, 0x7FFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_int16_array() {
    REGISTER_SHARED_INT16_ARRAY.p().construct(Some(test_shared_int16_array), c"SharedInt16Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_int16_array() {
    REGISTER_TEST_SHARED_INT16_ARRAY.p().construct(
        Some(test_shared_int16_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedInt16Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_INT16_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint32_array() {
    typed_array_test_helper_u32::<SharedArrayBuffer, true>(EXTERNAL_UINT32_ARRAY, 0, (2147483647u32 * 2 + 1) as isize);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint32_array() {
    REGISTER_SHARED_UINT32_ARRAY.p().construct(Some(test_shared_uint32_array), c"SharedUint32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_uint32_array() {
    REGISTER_TEST_SHARED_UINT32_ARRAY.p().construct(
        Some(test_shared_uint32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedUint32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_int32_array() {
    typed_array_test_helper_i32::<SharedArrayBuffer, true>(
        EXTERNAL_INT32_ARRAY,
        (-2147483647i32 - 1) as isize,
        2147483647,
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_int32_array() {
    REGISTER_SHARED_INT32_ARRAY.p().construct(Some(test_shared_int32_array), c"SharedInt32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_int32_array() {
    REGISTER_TEST_SHARED_INT32_ARRAY.p().construct(
        Some(test_shared_int32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedInt32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_INT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_float32_array() {
    typed_array_test_helper_f32::<SharedArrayBuffer, true>(EXTERNAL_FLOAT32_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_float32_array() {
    REGISTER_SHARED_FLOAT32_ARRAY.p().construct(Some(test_shared_float32_array), c"SharedFloat32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_float32_array() {
    REGISTER_TEST_SHARED_FLOAT32_ARRAY.p().construct(
        Some(test_shared_float32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedFloat32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_FLOAT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_float64_array() {
    typed_array_test_helper_f64::<SharedArrayBuffer, true>(EXTERNAL_FLOAT64_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_float64_array() {
    REGISTER_SHARED_FLOAT64_ARRAY.p().construct(Some(test_shared_float64_array), c"SharedFloat64Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_float64_array() {
    REGISTER_TEST_SHARED_FLOAT64_ARRAY.p().construct(
        Some(test_shared_float64_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedFloat64Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_FLOAT64_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint8_clamped_array() {
    typed_array_test_helper::<Uint8ClampedArray, SharedArrayBuffer, true>(EXTERNAL_UINT8_CLAMPED_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint8_clamped_array() {
    REGISTER_SHARED_UINT8_CLAMPED_ARRAY
        .p()
        .construct(Some(test_shared_uint8_clamped_array), c"SharedUint8ClampedArray".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_uint8_clamped_array() {
    REGISTER_TEST_SHARED_UINT8_CLAMPED_ARRAY.p().construct(
        Some(test_shared_uint8_clamped_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedUint8ClampedArray".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_UINT8_CLAMPED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_data_view() {
    let size: i32 = 50;
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab =
        SharedArrayBuffer::make_usize(isolate, (2 + size) as usize, BackingStoreInitializationMode::ZeroInitialized);
    let dv = DataView::make(Local::from_local_shared_array_buffer(ab), 2, size as usize);
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_data_view(dv),
    );
    check_eq!(2, dv.byte_offset(), c"2u == dv->ByteOffset()");
    check_eq!(size, dv.byte_length() as i32, c"kSize == static_cast<int>(dv->ByteLength())");
    check!(
        Ptr::to(&mut ab.equals(env.local(), Local::<Value>::from_local_array_buffer_base(dv.get_buffer())))
            .from_just_move(),
        c"ab->Equals(env.local(), dv->GetBuffer()).FromJust()"
    );
    check!(
        Ptr::to(&mut ab.equals(env.local(), Local::from_local_array_buffer(dv.buffer()))).from_just_move(),
        c"ab->Equals(env.local(), dv->Buffer()).FromJust()"
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_dv = Utils::open_direct_handle_data_view(dv.deref());
    check!(!i_dv.is_length_tracking(), c"!i_dv->is_length_tracking()");
    check!(!i_dv.is_backed_by_rab(), c"!i_dv->is_backed_by_rab()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_data_view() {
    REGISTER_SHARED_DATA_VIEW.p().construct(Some(test_shared_data_view), c"SharedDataView".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_data_view() {
    REGISTER_TEST_SHARED_DATA_VIEW.p().construct(
        Some(test_shared_data_view),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"SharedDataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_uint8_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint8Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_uint8_array(), v8_fatal, c"result->IsUint8Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint8_array(result.as_uint8_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint8_array() {
    REGISTER_IS_UINT8_ARRAY.p().construct(Some(test_is_uint8_array), c"IsUint8Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_uint8_array() {
    REGISTER_TEST_IS_UINT8_ARRAY.p().construct(
        Some(test_is_uint8_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsUint8Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT8_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_int8_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Int8Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_int8_array(), v8_fatal, c"result->IsInt8Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int8_array(result.as_int8_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_int8_array() {
    REGISTER_IS_INT8_ARRAY.p().construct(Some(test_is_int8_array), c"IsInt8Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_int8_array() {
    REGISTER_TEST_IS_INT8_ARRAY.p().construct(
        Some(test_is_int8_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsInt8Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_INT8_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_uint16_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint16Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_uint16_array(), v8_fatal, c"result->IsUint16Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint16_array(result.as_uint16_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint16_array() {
    REGISTER_IS_UINT16_ARRAY.p().construct(Some(test_is_uint16_array), c"IsUint16Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_uint16_array() {
    REGISTER_TEST_IS_UINT16_ARRAY.p().construct(
        Some(test_is_uint16_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsUint16Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT16_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_int16_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Int16Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_int16_array(), v8_fatal, c"result->IsInt16Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int16_array(result.as_int16_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_int16_array() {
    REGISTER_IS_INT16_ARRAY.p().construct(Some(test_is_int16_array), c"IsInt16Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_int16_array() {
    REGISTER_TEST_IS_INT16_ARRAY.p().construct(
        Some(test_is_int16_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsInt16Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_INT16_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_uint32_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint32Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_uint32_array(), v8_fatal, c"result->IsUint32Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint32_array(result.as_uint32_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint32_array() {
    REGISTER_IS_UINT32_ARRAY.p().construct(Some(test_is_uint32_array), c"IsUint32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_uint32_array() {
    REGISTER_TEST_IS_UINT32_ARRAY.p().construct(
        Some(test_is_uint32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsUint32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_int32_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Int32Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_int32_array(), v8_fatal, c"result->IsInt32Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_int32_array(result.as_int32_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_int32_array() {
    REGISTER_IS_INT32_ARRAY.p().construct(Some(test_is_int32_array), c"IsInt32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_int32_array() {
    REGISTER_TEST_IS_INT32_ARRAY.p().construct(
        Some(test_is_int32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsInt32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_INT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_float32_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Float32Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_float32_array(), v8_fatal, c"result->IsFloat32Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float32_array(result.as_float32_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_float32_array() {
    REGISTER_IS_FLOAT32_ARRAY.p().construct(Some(test_is_float32_array), c"IsFloat32Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_float32_array() {
    REGISTER_TEST_IS_FLOAT32_ARRAY.p().construct(
        Some(test_is_float32_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsFloat32Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_FLOAT32_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_float64_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Float64Array(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_float64_array(), v8_fatal, c"result->IsFloat64Array()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_float64_array(result.as_float64_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_float64_array() {
    REGISTER_IS_FLOAT64_ARRAY.p().construct(Some(test_is_float64_array), c"IsFloat64Array".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_float64_array() {
    REGISTER_TEST_IS_FLOAT64_ARRAY.p().construct(
        Some(test_is_float64_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsFloat64Array".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_FLOAT64_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_uint8_clamped_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new Uint8ClampedArray(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_uint8_clamped_array(), v8_fatal, c"result->IsUint8ClampedArray()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_uint8_clamped_array(result.as_uint8_clamped_array()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint8_clamped_array() {
    REGISTER_IS_UINT8_CLAMPED_ARRAY.p().construct(Some(test_is_uint8_clamped_array), c"IsUint8ClampedArray".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_uint8_clamped_array() {
    REGISTER_TEST_IS_UINT8_CLAMPED_ARRAY.p().construct(
        Some(test_is_uint8_clamped_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsUint8ClampedArray".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_UINT8_CLAMPED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_is_data_view() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let result = compile_run_str(c"var ab = new ArrayBuffer(128);new DataView(ab)".p());
    rt::check!(result.is_array_buffer_view(), v8_fatal, c"result->IsArrayBufferView()");
    rt::check!(result.is_data_view(), v8_fatal, c"result->IsDataView()");
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_data_view(result.as_data_view()),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_IS_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_data_view() {
    REGISTER_IS_DATA_VIEW.p().construct(Some(test_is_data_view), c"IsDataView".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_is_data_view() {
    REGISTER_TEST_IS_DATA_VIEW.p().construct(
        Some(test_is_data_view),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"IsDataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_IS_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_internal_fields_on_typed_array() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = env.local();
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer = ArrayBuffer::make_usize(isolate, 1, BackingStoreInitializationMode::ZeroInitialized);
    let array = Uint8Array::make(Local::from_local_array_buffer(buffer), 0, 1);
    for i in 0..ArrayBufferView::INTERNAL_FIELD_COUNT {
        let _cmp = array.get_aligned_pointer_from_internal_field(i, EMBEDDER_DATA_TYPE_TAG_DEFAULT).is_null();
        rt::check!(_cmp, v8_fatal, c"static_cast<void*>(nullptr) == array->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)");
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INTERNAL_FIELDS_ON_TYPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_internal_fields_on_typed_array() {
    REGISTER_TEST_INTERNAL_FIELDS_ON_TYPED_ARRAY.p().construct(
        Some(test_internal_fields_on_typed_array),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"InternalFieldsOnTypedArray".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERNAL_FIELDS_ON_TYPED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_internal_fields_on_data_view() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = env.local();
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer = ArrayBuffer::make_usize(isolate, 1, BackingStoreInitializationMode::ZeroInitialized);
    let array = DataView::make(Local::from_local_array_buffer(buffer), 0, 1);
    for i in 0..ArrayBufferView::INTERNAL_FIELD_COUNT {
        let _cmp = array.get_aligned_pointer_from_internal_field(i, EMBEDDER_DATA_TYPE_TAG_DEFAULT).is_null();
        rt::check!(_cmp, v8_fatal, c"static_cast<void*>(nullptr) == array->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)");
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INTERNAL_FIELDS_ON_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_internal_fields_on_data_view() {
    REGISTER_TEST_INTERNAL_FIELDS_ON_DATA_VIEW.p().construct(
        Some(test_internal_fields_on_data_view),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"InternalFieldsOnDataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_INTERNAL_FIELDS_ON_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_detached_array_buffer_views_pretend_offset_and_length_are_zero() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = env.local();
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer =
        Local::<ArrayBuffer>::cast(compile_run_str(c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); ab".p()));
    let fixed_length_ta = Uint16Array::make(Local::from_local_array_buffer(buffer), 2, 1);
    // Length-tracking TypedArrays cannot (yet) be constructed via the API.
    let length_tracking_ta = Local::<Uint16Array>::cast(compile_run_str(c"new Uint16Array(ab, 2)".p()));
    // RAB/GSAB-backed DataViews cannot (yet) be constructed via the API.
    let fixed_length_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1, 1)".p()));
    let length_tracking_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1)".p()));
    check_eq_2!(2, fixed_length_ta.byte_offset(), c"2 == fixed_length_ta->ByteOffset()");
    check_eq_2!(2, length_tracking_ta.byte_offset(), c"2 == length_tracking_ta->ByteOffset()");
    check_eq_2!(1, fixed_length_dv.byte_offset(), c"1 == fixed_length_dv->ByteOffset()");
    check_eq_2!(1, length_tracking_dv.byte_offset(), c"1 == length_tracking_dv->ByteOffset()");
    check_eq_2!(2, fixed_length_ta.byte_length(), c"2 == fixed_length_ta->ByteLength()");
    check_eq_2!(98, length_tracking_ta.byte_length(), c"98 == length_tracking_ta->ByteLength()");
    check_eq_2!(1, fixed_length_dv.byte_length(), c"1 == fixed_length_dv->ByteLength()");
    check_eq_2!(99, length_tracking_dv.byte_length(), c"99 == length_tracking_dv->ByteLength()");
    check_eq_2!(1, fixed_length_ta.length(), c"1 == fixed_length_ta->Length()");
    check_eq_2!(49, length_tracking_ta.length(), c"49 == length_tracking_ta->Length()");
    buffer.detach_with_key(Local::new()).check();
    check_eq_2!(0, fixed_length_ta.byte_offset(), c"0 == fixed_length_ta->ByteOffset()");
    check_eq_2!(0, length_tracking_ta.byte_offset(), c"0 == length_tracking_ta->ByteOffset()");
    check_eq_2!(0, fixed_length_dv.byte_offset(), c"0 == fixed_length_dv->ByteOffset()");
    check_eq_2!(0, length_tracking_dv.byte_offset(), c"0 == length_tracking_dv->ByteOffset()");
    check_eq_2!(0, fixed_length_ta.byte_length(), c"0 == fixed_length_ta->ByteLength()");
    check_eq_2!(0, length_tracking_ta.byte_length(), c"0 == length_tracking_ta->ByteLength()");
    check_eq_2!(0, fixed_length_dv.byte_length(), c"0 == fixed_length_dv->ByteLength()");
    check_eq_2!(0, length_tracking_dv.byte_length(), c"0 == length_tracking_dv->ByteLength()");
    check_eq_2!(0, fixed_length_ta.length(), c"0 == fixed_length_ta->Length()");
    check_eq_2!(0, length_tracking_ta.length(), c"0 == length_tracking_ta->Length()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DETACHED_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_detached_array_buffer_views_pretend_offset_and_length_are_zero() {
    REGISTER_TEST_DETACHED_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p().construct(
        Some(test_detached_array_buffer_views_pretend_offset_and_length_are_zero),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"DetachedArrayBufferViewsPretendOffsetAndLengthAreZero".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_DETACHED_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_out_of_bounds_array_buffer_views_pretend_offset_and_length_are_zero() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let context = env.local();
    rt::object!(context_scope = ContextScope::construct(context));
    let buffer =
        Local::<ArrayBuffer>::cast(compile_run_str(c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); ab".p()));
    let fixed_length_ta = Uint16Array::make(Local::from_local_array_buffer(buffer), 2, 1);
    // Length-tracking TypedArrays cannot (yet) be constructed via the API.
    let length_tracking_ta = Local::<Uint16Array>::cast(compile_run_str(c"new Uint16Array(ab, 2)".p()));
    // RAB/GSAB-backed DataViews cannot (yet) be constructed via the API.
    let fixed_length_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1, 1)".p()));
    let length_tracking_dv = Local::<DataView>::cast(compile_run_str(c"new DataView(ab, 1)".p()));
    check_eq_2!(2, fixed_length_ta.byte_offset(), c"2 == fixed_length_ta->ByteOffset()");
    check_eq_2!(2, length_tracking_ta.byte_offset(), c"2 == length_tracking_ta->ByteOffset()");
    check_eq_2!(1, fixed_length_dv.byte_offset(), c"1 == fixed_length_dv->ByteOffset()");
    check_eq_2!(1, length_tracking_dv.byte_offset(), c"1 == length_tracking_dv->ByteOffset()");
    check_eq_2!(2, fixed_length_ta.byte_length(), c"2 == fixed_length_ta->ByteLength()");
    check_eq_2!(98, length_tracking_ta.byte_length(), c"98 == length_tracking_ta->ByteLength()");
    check_eq_2!(1, fixed_length_dv.byte_length(), c"1 == fixed_length_dv->ByteLength()");
    check_eq_2!(99, length_tracking_dv.byte_length(), c"99 == length_tracking_dv->ByteLength()");
    check_eq_2!(1, fixed_length_ta.length(), c"1 == fixed_length_ta->Length()");
    check_eq_2!(49, length_tracking_ta.length(), c"49 == length_tracking_ta->Length()");
    compile_run_str(c"ab.resize(0)".p());
    check_eq_2!(0, fixed_length_ta.byte_offset(), c"0 == fixed_length_ta->ByteOffset()");
    check_eq_2!(0, length_tracking_ta.byte_offset(), c"0 == length_tracking_ta->ByteOffset()");
    check_eq_2!(0, fixed_length_dv.byte_offset(), c"0 == fixed_length_dv->ByteOffset()");
    check_eq_2!(0, length_tracking_dv.byte_offset(), c"0 == length_tracking_dv->ByteOffset()");
    check_eq_2!(0, fixed_length_ta.byte_length(), c"0 == fixed_length_ta->ByteLength()");
    check_eq_2!(0, length_tracking_ta.byte_length(), c"0 == length_tracking_ta->ByteLength()");
    check_eq_2!(0, fixed_length_dv.byte_length(), c"0 == fixed_length_dv->ByteLength()");
    check_eq_2!(0, length_tracking_dv.byte_length(), c"0 == length_tracking_dv->ByteLength()");
    check_eq_2!(0, fixed_length_ta.length(), c"0 == fixed_length_ta->Length()");
    check_eq_2!(0, length_tracking_ta.length(), c"0 == length_tracking_ta->Length()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OUT_OF_BOUNDS_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_out_of_bounds_array_buffer_views_pretend_offset_and_length_are_zero() {
    REGISTER_TEST_OUT_OF_BOUNDS_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p().construct(
        Some(test_out_of_bounds_array_buffer_views_pretend_offset_and_length_are_zero),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OutOfBoundsArrayBufferViewsPretendOffsetAndLengthAreZero".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OUT_OF_BOUNDS_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_has_buffer(array_name: Ptr<i8>, elem_size: usize) {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(source, array<i8, 128>);
    // Test on-heap sizes.
    let mut size: usize = 0;
    while size <= JSTypedArray::MAX_SIZE_IN_HEAP {
        let length: usize = rt::div(size, elem_size);
        snprintf(span::from_array_mut(source), c"new %sArray(%zu)".p(), rt::va!(array_name, length));
        let typed_array = Local::<TypedArray>::cast(compile_run_str(source.data_mut()));
        check_eq!(length, typed_array.length(), c"length == typed_array->Length()");
        // Should not (yet) have a buffer.
        check!(!typed_array.has_buffer(), c"!typed_array->HasBuffer()");
        // Get the buffer and check its length.
        let i_typed_array = Utils::open_direct_handle_typed_array(typed_array.deref());
        let i_array_buffer1 = i_typed_array.get_buffer(env.i_isolate());
        check_eq!(size, i_array_buffer1.byte_length(), c"size == i_array_buffer1->byte_length()");
        check!(typed_array.has_buffer(), c"typed_array->HasBuffer()");
        // Should have the same buffer each time.
        let i_array_buffer2 = i_typed_array.get_buffer(env.i_isolate());
        check!(
            i_array_buffer1.base.is_identical_to_handle_base(i_array_buffer2.base),
            c"i_array_buffer1.is_identical_to(i_array_buffer2)"
        );
        size = size.wrapping_add(elem_size);
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_has_buffer(array_name: Ptr<i8>, elem_size: usize) {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::local!(source, array<i8, 128>);
    // Test off-heap sizes.
    let mut size = JSTypedArray::MAX_SIZE_IN_HEAP;
    for _ in 0..3i32 {
        let length: usize = 1usize.wrapping_add(rt::div(size, elem_size));
        snprintf(span::from_array_mut(source), c"new %sArray(%zu)".p(), rt::va!(array_name, length));
        let typed_array = Local::<TypedArray>::cast(compile_run_str(source.data_mut()));
        check_eq!(length, typed_array.length(), c"length == typed_array->Length()");
        // Should already have a buffer.
        check!(typed_array.has_buffer(), c"typed_array->HasBuffer()");
        // Get the buffer and check its length.
        let i_typed_array = Utils::open_direct_handle_typed_array(typed_array.deref());
        let i_array_buffer1 = i_typed_array.get_buffer(env.i_isolate());
        check_eq!(
            length.wrapping_mul(elem_size),
            i_array_buffer1.byte_length(),
            c"length * elem_size == i_array_buffer1->byte_length()"
        );
        size = size.wrapping_mul(2);
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_uint8_has_buffer() { test_off_heap_has_buffer(c"Uint8".p(), 1); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_uint8_array_has_buffer() { test_on_heap_has_buffer(c"Uint8".p(), 1); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_UINT8_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_uint8_has_buffer() {
    REGISTER_TEST_OFF_HEAP_UINT8_HAS_BUFFER.p().construct(
        Some(test_off_heap_uint8_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Uint8_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_UINT8_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_UINT8_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_uint8_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_UINT8_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_uint8_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Uint8Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_UINT8_ARRAY_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_int8_has_buffer() { test_off_heap_has_buffer(c"Int8".p(), 1); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_int8_array_has_buffer() { test_on_heap_has_buffer(c"Int8".p(), 1); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_INT8_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_int8_has_buffer() {
    REGISTER_TEST_OFF_HEAP_INT8_HAS_BUFFER.p().construct(
        Some(test_off_heap_int8_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Int8_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_INT8_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_INT8_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_int8_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_INT8_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_int8_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Int8Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_INT8_ARRAY_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_uint16_has_buffer() { test_off_heap_has_buffer(c"Uint16".p(), 2); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_uint16_array_has_buffer() { test_on_heap_has_buffer(c"Uint16".p(), 2); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_UINT16_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_uint16_has_buffer() {
    REGISTER_TEST_OFF_HEAP_UINT16_HAS_BUFFER.p().construct(
        Some(test_off_heap_uint16_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Uint16_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_UINT16_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_UINT16_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_uint16_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_UINT16_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_uint16_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Uint16Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_UINT16_ARRAY_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_int16_has_buffer() { test_off_heap_has_buffer(c"Int16".p(), 2); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_int16_array_has_buffer() { test_on_heap_has_buffer(c"Int16".p(), 2); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_INT16_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_int16_has_buffer() {
    REGISTER_TEST_OFF_HEAP_INT16_HAS_BUFFER.p().construct(
        Some(test_off_heap_int16_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Int16_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_INT16_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_INT16_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_int16_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_INT16_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_int16_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Int16Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_INT16_ARRAY_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_uint32_has_buffer() { test_off_heap_has_buffer(c"Uint32".p(), 4); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_uint32_array_has_buffer() { test_on_heap_has_buffer(c"Uint32".p(), 4); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_UINT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_uint32_has_buffer() {
    REGISTER_TEST_OFF_HEAP_UINT32_HAS_BUFFER.p().construct(
        Some(test_off_heap_uint32_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Uint32_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_UINT32_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_UINT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_uint32_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_UINT32_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_uint32_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Uint32Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_UINT32_ARRAY_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_int32_has_buffer() { test_off_heap_has_buffer(c"Int32".p(), 4); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_int32_array_has_buffer() { test_on_heap_has_buffer(c"Int32".p(), 4); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_INT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_int32_has_buffer() {
    REGISTER_TEST_OFF_HEAP_INT32_HAS_BUFFER.p().construct(
        Some(test_off_heap_int32_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Int32_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_INT32_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_INT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_int32_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_INT32_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_int32_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Int32Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_INT32_ARRAY_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_float32_has_buffer() { test_off_heap_has_buffer(c"Float32".p(), 4); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_float32_array_has_buffer() { test_on_heap_has_buffer(c"Float32".p(), 4); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_FLOAT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_float32_has_buffer() {
    REGISTER_TEST_OFF_HEAP_FLOAT32_HAS_BUFFER.p().construct(
        Some(test_off_heap_float32_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Float32_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_FLOAT32_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_FLOAT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_float32_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_FLOAT32_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_float32_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Float32Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_FLOAT32_ARRAY_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_float64_has_buffer() { test_off_heap_has_buffer(c"Float64".p(), 8); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_float64_array_has_buffer() { test_on_heap_has_buffer(c"Float64".p(), 8); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_FLOAT64_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_off_heap_float64_has_buffer() {
    REGISTER_TEST_OFF_HEAP_FLOAT64_HAS_BUFFER.p().construct(
        Some(test_off_heap_float64_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OffHeap_Float64_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_OFF_HEAP_FLOAT64_HAS_BUFFER.p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_FLOAT64_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_on_heap_float64_array_has_buffer() {
    REGISTER_TEST_ON_HEAP_FLOAT64_ARRAY_HAS_BUFFER.p().construct(
        Some(test_on_heap_float64_array_has_buffer),
        c"../../test/cctest/test-api-typed-array.cc".p(),
        c"OnHeap_Float64Array_HasBuffer".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ON_HEAP_FLOAT64_ARRAY_HAS_BUFFER.p());
}
