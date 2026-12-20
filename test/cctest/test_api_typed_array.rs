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
use crate::src::handles::handles::DirectHandle;
use crate::src::objects::js_array_buffer::JSTypedArray;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::union::JSAny;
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
use crate::include::{v8_object, v8_typed_array};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, ArrayBufferView, BackingStore, DataView, SharedArrayBuffer,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::{ContextScope, ExtensionConfiguration};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{HandleScope, New};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::EMBEDDER_DATA_TYPE_TAG_DEFAULT;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_template::ObjectTemplate;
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
use crate::src::base::logging::{check, check_eq_3, cmp_eq_impl_i32_usize, cmp_eq_impl_void, v8_fatal};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strings::sn_print_f;
#[cfg(not(feature = "libv8.so"))]
use crate::src::common::globals::{
    EXTERNAL_FLOAT32_ARRAY, EXTERNAL_FLOAT64_ARRAY, EXTERNAL_INT16_ARRAY, EXTERNAL_INT32_ARRAY, EXTERNAL_INT8_ARRAY,
    EXTERNAL_UINT16_ARRAY, EXTERNAL_UINT32_ARRAY, EXTERNAL_UINT8_ARRAY, EXTERNAL_UINT8_CLAMPED_ARRAY,
    ExternalArrayType,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::logging::cmp_eq_impl_u32;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSArrayBufferView};
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::cctest::test_api_array_buffer::Make_2;

pub unsafe fn check_element_value(isolate: *mut Isolate, expected: i32, obj: DirectHandle<JSAny>, offset: i32) {
    let element = Object::get_element(isolate, obj, offset as u32).to_handle_checked().deref_object();
    check_eq!(expected, Smi::to_int(element), c"expected == i::Smi::ToInt(element)");
}

pub trait OpenDirectHandle<T>: Sized {
    unsafe fn open_direct_handle(that: *const T) -> DirectHandle<JSTypedArray>;
}

pub trait Make: Sized {
    unsafe fn make(
        v8_isolate: *mut v8_isolate::Isolate,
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
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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

#[cfg(feature = "cctest")]
pub unsafe fn typed_array_test_helper<ArrayBufferType: Copy, TypedArray: Copy, const N: bool>(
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
    let ta = <TypedArray as Make_2>::make(
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
        2 * size_of::<u8>(),
        element_count as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        <Local<ArrayBufferView> as test_api_array_buffer::New<TypedArray>>::new(ta),
    );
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        <Local<v8_typed_array::TypedArray> as test_api_array_buffer::New<TypedArray>>::new(ta),
        element_count,
        array_type,
        low,
        high,
    );
    // TODO(v8:11111): Use API functions for testing these, once they're exposed
    // via the API.
    let i_ta = <Utils as OpenDirectHandle<TypedArray>>::open_direct_handle(Local::<TypedArray>::deref(&raw const ta));
    check!(
        !JSArrayBufferView::is_length_tracking(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_length_tracking()"
    );
    check!(
        !JSArrayBufferView::is_backed_by_rab(i_ta.arrow().arrow().arrow() as *const JSArrayBufferView),
        c"!i_ta->is_backed_by_rab()"
    );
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
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        <Local<ArrayBufferBase> as New<ArrayBufferType>>::new(ab),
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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

#[cfg(feature = "cctest")]
pub unsafe fn test_uint8_array() {
    typed_array_test_helper::<ArrayBuffer, Uint8Array, false>(EXTERNAL_UINT8_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint8_array() {
    RegisterThreadedTest::construct(REGISTER_UINT8_ARRAY.p(), Some(test_uint8_array), c"Uint8Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_int8_array() { typed_array_test_helper_i8::<ArrayBuffer, false>(EXTERNAL_INT8_ARRAY, -0x80, 0x7F); }

#[cfg(feature = "cctest")]
pub static REGISTER_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_int8_array() {
    RegisterThreadedTest::construct(REGISTER_INT8_ARRAY.p(), Some(test_int8_array), c"Int8Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_uint16_array() {
    typed_array_test_helper_u16::<ArrayBuffer, false>(EXTERNAL_UINT16_ARRAY, 0, 0xFFFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint16_array() {
    RegisterThreadedTest::construct(REGISTER_UINT16_ARRAY.p(), Some(test_uint16_array), c"Uint16Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_int16_array() {
    typed_array_test_helper_i16::<ArrayBuffer, false>(EXTERNAL_INT16_ARRAY, -0x8000, 0x7FFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_int16_array() {
    RegisterThreadedTest::construct(REGISTER_INT16_ARRAY.p(), Some(test_int16_array), c"Int16Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_uint32_array() {
    typed_array_test_helper_u32::<ArrayBuffer, false>(EXTERNAL_UINT32_ARRAY, 0, (2147483647u32 * 2 + 1) as isize);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint32_array() {
    RegisterThreadedTest::construct(REGISTER_UINT32_ARRAY.p(), Some(test_uint32_array), c"Uint32Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_int32_array() {
    typed_array_test_helper_i32::<ArrayBuffer, false>(EXTERNAL_INT32_ARRAY, (-2147483647i32 - 1) as isize, 2147483647);
}

#[cfg(feature = "cctest")]
pub static REGISTER_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_int32_array() {
    RegisterThreadedTest::construct(REGISTER_INT32_ARRAY.p(), Some(test_int32_array), c"Int32Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_float32_array() {
    typed_array_test_helper_f32::<ArrayBuffer, false>(EXTERNAL_FLOAT32_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_float32_array() {
    RegisterThreadedTest::construct(REGISTER_FLOAT32_ARRAY.p(), Some(test_float32_array), c"Float32Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_float64_array() {
    typed_array_test_helper_f64::<ArrayBuffer, false>(EXTERNAL_FLOAT64_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_float64_array() {
    RegisterThreadedTest::construct(REGISTER_FLOAT64_ARRAY.p(), Some(test_float64_array), c"Float64Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_uint8_clamped_array() {
    typed_array_test_helper::<ArrayBuffer, Uint8ClampedArray, false>(EXTERNAL_UINT8_CLAMPED_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_uint8_clamped_array() {
    RegisterThreadedTest::construct(
        REGISTER_UINT8_CLAMPED_ARRAY.p(),
        Some(test_uint8_clamped_array),
        c"Uint8ClampedArray".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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
    let _cmp = cmp_eq_impl_u32(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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

#[cfg(feature = "cctest")]
pub static REGISTER_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_data_view() {
    RegisterThreadedTest::construct(REGISTER_DATA_VIEW.p(), Some(test_data_view), c"DataView".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint8_array() {
    typed_array_test_helper::<SharedArrayBuffer, Uint8Array, true>(EXTERNAL_UINT8_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint8_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT8_ARRAY.p(),
        Some(test_shared_uint8_array),
        c"SharedUint8Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_int8_array() {
    typed_array_test_helper_i8::<SharedArrayBuffer, true>(EXTERNAL_INT8_ARRAY, -0x80, 0x7F);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_int8_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_INT8_ARRAY.p(),
        Some(test_shared_int8_array),
        c"SharedInt8Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint16_array() {
    typed_array_test_helper_u16::<SharedArrayBuffer, true>(EXTERNAL_UINT16_ARRAY, 0, 0xFFFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint16_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT16_ARRAY.p(),
        Some(test_shared_uint16_array),
        c"SharedUint16Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_int16_array() {
    typed_array_test_helper_i16::<SharedArrayBuffer, true>(EXTERNAL_INT16_ARRAY, -0x8000, 0x7FFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_int16_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_INT16_ARRAY.p(),
        Some(test_shared_int16_array),
        c"SharedInt16Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint32_array() {
    typed_array_test_helper_u32::<SharedArrayBuffer, true>(EXTERNAL_UINT32_ARRAY, 0, (2147483647u32 * 2 + 1) as isize);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint32_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT32_ARRAY.p(),
        Some(test_shared_uint32_array),
        c"SharedUint32Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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
    RegisterThreadedTest::construct(
        REGISTER_SHARED_INT32_ARRAY.p(),
        Some(test_shared_int32_array),
        c"SharedInt32Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_float32_array() {
    typed_array_test_helper_f32::<SharedArrayBuffer, true>(EXTERNAL_FLOAT32_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_float32_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_FLOAT32_ARRAY.p(),
        Some(test_shared_float32_array),
        c"SharedFloat32Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_float64_array() {
    typed_array_test_helper_f64::<SharedArrayBuffer, true>(EXTERNAL_FLOAT64_ARRAY, -500, 500);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_float64_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_FLOAT64_ARRAY.p(),
        Some(test_shared_float64_array),
        c"SharedFloat64Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_uint8_clamped_array() {
    typed_array_test_helper::<SharedArrayBuffer, Uint8ClampedArray, true>(EXTERNAL_UINT8_CLAMPED_ARRAY, 0, 0xFF);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_uint8_clamped_array() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_UINT8_CLAMPED_ARRAY.p(),
        Some(test_shared_uint8_clamped_array),
        c"SharedUint8ClampedArray".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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
    let _cmp = cmp_eq_impl_u32(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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
        Maybe::<bool>::from_just_move(&mut Value::equals(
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

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_data_view() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_DATA_VIEW.p(),
        Some(test_shared_data_view),
        c"SharedDataView".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint8_array() {
    RegisterThreadedTest::construct(REGISTER_IS_UINT8_ARRAY.p(), Some(test_is_uint8_array), c"IsUint8Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_INT8_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_int8_array() {
    RegisterThreadedTest::construct(REGISTER_IS_INT8_ARRAY.p(), Some(test_is_int8_array), c"IsInt8Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_INT8_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint16_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_UINT16_ARRAY.p(),
        Some(test_is_uint16_array),
        c"IsUint16Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_INT16_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_int16_array() {
    RegisterThreadedTest::construct(REGISTER_IS_INT16_ARRAY.p(), Some(test_is_int16_array), c"IsInt16Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_INT16_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint32_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_UINT32_ARRAY.p(),
        Some(test_is_uint32_array),
        c"IsUint32Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_INT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_int32_array() {
    RegisterThreadedTest::construct(REGISTER_IS_INT32_ARRAY.p(), Some(test_is_int32_array), c"IsInt32Array".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_INT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_FLOAT32_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_float32_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_FLOAT32_ARRAY.p(),
        Some(test_is_float32_array),
        c"IsFloat32Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_FLOAT32_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_FLOAT64_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_float64_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_FLOAT64_ARRAY.p(),
        Some(test_is_float64_array),
        c"IsFloat64Array".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_FLOAT64_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_UINT8_CLAMPED_ARRAY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_uint8_clamped_array() {
    RegisterThreadedTest::construct(
        REGISTER_IS_UINT8_CLAMPED_ARRAY.p(),
        Some(test_is_uint8_clamped_array),
        c"IsUint8ClampedArray".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_UINT8_CLAMPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_IS_DATA_VIEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_is_data_view() {
    RegisterThreadedTest::construct(REGISTER_IS_DATA_VIEW.p(), Some(test_is_data_view), c"IsDataView".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_IS_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INTERNAL_FIELDS_ON_TYPED_ARRAY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_INTERNAL_FIELDS_ON_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_DETACHED_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OUT_OF_BOUNDS_ARRAY_BUFFER_VIEWS_PRETEND_OFFSET_AND_LENGTH_ARE_ZERO: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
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
            <span<i8>>::from_array_mut::<array<i8, 128>, 128>(source),
            c"new %sArray(%zu)".as_ptr(),
            rt::va!(array_name, length),
        );
        let typed_array = Local::<TypedArray>::cast(compile_run_str(array::<i8, 128>::data_mut(source)));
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

#[cfg(feature = "cctest")]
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
            <span<i8>>::from_array_mut::<array<i8, 128>, 128>(source),
            c"new %sArray(%zu)".as_ptr(),
            rt::va!(array_name, length),
        );
        let typed_array = Local::<TypedArray>::cast(compile_run_str(array::<i8, 128>::data_mut(source)));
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_uint8_has_buffer() { test_off_heap_has_buffer(c"Uint8".as_ptr(), 1); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_uint8_array_has_buffer() { test_on_heap_has_buffer(c"Uint8".as_ptr(), 1); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_UINT8_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_UINT8_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_int8_has_buffer() { test_off_heap_has_buffer(c"Int8".as_ptr(), 1); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_int8_array_has_buffer() { test_on_heap_has_buffer(c"Int8".as_ptr(), 1); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_INT8_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_INT8_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_uint16_has_buffer() { test_off_heap_has_buffer(c"Uint16".as_ptr(), 2); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_uint16_array_has_buffer() { test_on_heap_has_buffer(c"Uint16".as_ptr(), 2); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_UINT16_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_UINT16_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_int16_has_buffer() { test_off_heap_has_buffer(c"Int16".as_ptr(), 2); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_int16_array_has_buffer() { test_on_heap_has_buffer(c"Int16".as_ptr(), 2); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_INT16_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_INT16_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_uint32_has_buffer() { test_off_heap_has_buffer(c"Uint32".as_ptr(), 4); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_uint32_array_has_buffer() { test_on_heap_has_buffer(c"Uint32".as_ptr(), 4); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_UINT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_UINT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_int32_has_buffer() { test_off_heap_has_buffer(c"Int32".as_ptr(), 4); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_int32_array_has_buffer() { test_on_heap_has_buffer(c"Int32".as_ptr(), 4); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_INT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_INT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_float32_has_buffer() { test_off_heap_has_buffer(c"Float32".as_ptr(), 4); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_float32_array_has_buffer() { test_on_heap_has_buffer(c"Float32".as_ptr(), 4); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_FLOAT32_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_FLOAT32_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub unsafe fn test_off_heap_float64_has_buffer() { test_off_heap_has_buffer(c"Float64".as_ptr(), 8); }

#[cfg(feature = "cctest")]
pub unsafe fn test_on_heap_float64_array_has_buffer() { test_on_heap_has_buffer(c"Float64".as_ptr(), 8); }

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_OFF_HEAP_FLOAT64_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ON_HEAP_FLOAT64_ARRAY_HAS_BUFFER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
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
