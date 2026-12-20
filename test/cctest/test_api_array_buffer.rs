// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-array-buffer.cc

use crate::include::cppgc::garbage_collected::GarbageCollected_Wrappable;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferBase, ArrayBufferView, ArrayBuffer_Allocator, ArrayBuffer_Allocator_vtable, BackingStore,
    DataView, SharedArrayBuffer, backing_store_initialization_mode, backing_store_on_failure_mode,
};
use crate::include::v8_context::{Context, Context_Scope, ExtensionConfiguration};
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_exception::TryCatch;
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
use crate::include::v8_internal::{ValueHelper, kHeapObjectTag};
use crate::include::v8_isolate::{Isolate, Isolate_CreateParams};
use crate::include::v8_local_handle::{
    HandleScope, Local_ArrayBuffer, Local_ArrayBufferBase, Local_ArrayBufferView, Local_DataView, Local_Float32Array,
    Local_Float64Array, Local_Int16Array, Local_Int32Array, Local_Int8Array, Local_Object, Local_ObjectTemplate,
    Local_Primitive, Local_SharedArrayBuffer, Local_TypedArray, Local_Uint16Array, Local_Uint32Array, Local_Uint8Array,
    Local_Uint8ClampedArray, Local_Value, MaybeLocal_ArrayBuffer, MaybeLocal_ObjectTemplate, MaybeLocal_Value,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_i32};
use crate::include::v8_microtask_queue::MicrotaskQueue;
use crate::include::v8_object::{Object, Object_Wrappable, Object_WrapperTypeInfo, kEmbedderDataTypeTagDefault};
use crate::include::v8_platform::PageAllocator;
use crate::include::v8_primitive::Undefined;
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, TypedArray, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
use crate::include::v8_value::Value;
use crate::lib::__atomic::atomic::{__atomic_base_usize_0, atomic_usize};
use crate::lib::__atomic::memory_order::memory_order_seq_cst;
use crate::lib::__memory::shared_ptr::{__Cr_shared_ptr_Allocator_b4011, __Cr_shared_ptr_BackingStore_e6e27};
use crate::lib::span::span_i8;
use crate::src::api::api::Utils;
use crate::src::base::logging::{
    CmpEQImpl_i32_i32, CmpEQImpl_i32_usize, CmpEQImpl_usize_usize, CmpEQImpl_void_ptr_void_ptr, CmpGEImpl_usize_usize,
    V8_Fatal,
};
use crate::src::base::macros::Use;
use crate::src::base::strings::SNPrintF;
use crate::src::base::strong_alias::ImmutableFlag;
use crate::src::builtins::copies::lib::array::array_i8_1024;
use crate::src::builtins::copies::src::base::logging::CmpEQImpl_GCEpoch_ref_GCEpoch_ref;
use crate::src::copies::base::logging::{
    CmpEQImpl_isize_isize, CmpEQImpl_u32_usize, CmpEQImpl_usize_i32, CmpEQImpl_void_ptr_u8_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{__Cr_unique_ptr_BackingStore_0847e, unique_ptr_Allocator};
use crate::src::copies::lib::__vector::vector::vector_Global_ArrayBuffer;
use crate::src::copies::lib::span::span_u8;
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
use crate::src::objects::js_array_buffer::JSArrayBuffer;
use crate::src::sandbox::sandbox::EmptyBackingStoreBuffer;
use crate::test_::cctest::cctest::{
    CcTest, CompileRun, CompileRunChecked, LocalContext, RegisterThreadedTest, v8_compile, v8_run_int32value, v8_str,
};
use crate::test_::cctest::copies::include::cppgc::allocation::MakeGarbageCollected_Wrapper;
use crate::test_::cctest::copies::lib::__memory::shared_ptr::{
    make_shared_DummyAllocator_0, make_shared_NullptrAllocator_0, shared_ptr_DummyAllocator,
    shared_ptr_NullptrAllocator, weak_ptr_DummyAllocator, weak_ptr_NullptrAllocator,
};
use crate::test_::cctest::copies::src::base::logging::{
    CmpEQImpl_BackingStore_ptr_8582, CmpEQImpl_void_ptr_mutrtcvoid, CmpLTImpl_GCEpoch_ref_GCEpoch_ref,
};
use crate::test_::cctest::heap::heap_utils::{EmptyNewSpaceUsingGC, InvokeMajorGC, InvokeMinorGC};
use crate::test_::cctest::test_api::{
    CheckInternalFieldsAreZero_ArrayBuffer, CheckInternalFieldsAreZero_ArrayBufferView,
    CheckInternalFieldsAreZero_SharedArrayBuffer,
};
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_i32_u8;

pub static kUnreasonableSize: rt::Global<usize> = rt::Global::new(1 << 53);

pub unsafe fn CheckDataViewIsDetached(dv: Local_DataView) {
    let _cmp = CmpEQImpl_i32_i32(
        0,
        ArrayBufferView::ByteLength(Local_DataView::op_arrow(&raw const dv) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(dv->ByteLength())");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        ArrayBufferView::ByteOffset(Local_DataView::op_arrow(&raw const dv) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(dv->ByteOffset())");
}

pub unsafe fn CheckIsDetached(ta: Local_TypedArray) {
    let _cmp = CmpEQImpl_i32_i32(
        0,
        ArrayBufferView::ByteLength(Local_TypedArray::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(ta->ByteLength())");
    let _cmp = CmpEQImpl_i32_i32(0, TypedArray::Length(Local_TypedArray::op_arrow(&raw const ta)) as i32);
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        ArrayBufferView::ByteOffset(Local_TypedArray::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"0 == static_cast<int>(ta->ByteOffset())");
}

pub unsafe fn CheckIsTypedArrayVarDetached(name: *const i8) {
    rt::large!(source, array_i8_1024);
    SNPrintF(
        span_i8::new_i8_1024(source),
        c"%s.byteLength == 0 && %s.byteOffset == 0 && %s.length == 0".as_ptr(),
        rt::va!(name, name, name),
    );
    rt::check!(
        Value::IsTrue(Local_Value::op_arrow(&CompileRun(array_i8_1024::data(source)))),
        V8_Fatal,
        c"CompileRun(source.data())->IsTrue()"
    );
    let ta: Local_TypedArray = CompileRun(name).As_TypedArray();
    CheckIsDetached(ta);
}

pub unsafe fn CreateAndCheck_Float32Array_4(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Float32Array {
    let ta = Float32Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Float32Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Float32Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Float32Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length.wrapping_mul(4),
        ArrayBufferView::ByteLength(Local_Float32Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Float64Array_8(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Float64Array {
    let ta = Float64Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Float64Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Float64Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Float64Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length.wrapping_mul(8),
        ArrayBufferView::ByteLength(Local_Float64Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Int16Array_2(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Int16Array {
    let ta = Int16Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Int16Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Int16Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Int16Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length.wrapping_mul(2),
        ArrayBufferView::ByteLength(Local_Int16Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Int32Array_4(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Int32Array {
    let ta = Int32Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Int32Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Int32Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Int32Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length.wrapping_mul(4),
        ArrayBufferView::ByteLength(Local_Int32Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Int8Array_1(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Int8Array {
    let ta = Int8Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Int8Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Int8Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Int8Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        ArrayBufferView::ByteLength(Local_Int8Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Uint16Array_2(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Uint16Array {
    let ta = Uint16Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Uint16Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Uint16Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Uint16Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length.wrapping_mul(2),
        ArrayBufferView::ByteLength(Local_Uint16Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Uint32Array_4(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Uint32Array {
    let ta = Uint32Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Uint32Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Uint32Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Uint32Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length.wrapping_mul(4),
        ArrayBufferView::ByteLength(Local_Uint32Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Uint8Array_1(ab: Local_ArrayBuffer, byteOffset: i32, length: i32) -> Local_Uint8Array {
    let ta = Uint8Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Uint8Array(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Uint8Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Uint8Array::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        ArrayBufferView::ByteLength(Local_Uint8Array::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn CreateAndCheck_Uint8ClampedArray_1(
    ab: Local_ArrayBuffer,
    byteOffset: i32,
    length: i32,
) -> Local_Uint8ClampedArray {
    let ta = Uint8ClampedArray::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), byteOffset as usize, length as usize);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_Uint8ClampedArray(ta));
    let _cmp = CmpEQImpl_i32_i32(
        byteOffset,
        ArrayBufferView::ByteOffset(Local_Uint8ClampedArray::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"byteOffset == static_cast<int>(ta->ByteOffset())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        TypedArray::Length(Local_Uint8ClampedArray::op_arrow(&raw const ta) as *mut TypedArray) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length == static_cast<int>(ta->Length())");
    let _cmp = CmpEQImpl_i32_i32(
        length,
        ArrayBufferView::ByteLength(Local_Uint8ClampedArray::op_arrow(&raw const ta) as *mut ArrayBufferView) as i32,
    );
    rt::check!(_cmp, V8_Fatal, c"length * kElementSize == static_cast<int>(ta->ByteLength())");
    ta
}

pub unsafe fn Externalize(ab: Local_ArrayBuffer) -> __Cr_shared_ptr_BackingStore_e6e27 {
    let mut backing_store =
        ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase);
    let _backing_store = rt::guard(&raw mut backing_store);
    _backing_store.forget();
    backing_store
}

pub unsafe fn Externalize_Local_SharedArrayBuffer(ab: Local_SharedArrayBuffer) -> __Cr_shared_ptr_BackingStore_e6e27 {
    let mut backing_store =
        ArrayBufferBase::GetBackingStore(Local_SharedArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase);
    let _backing_store = rt::guard(&raw mut backing_store);
    _backing_store.forget();
    backing_store
}

pub unsafe fn TestArrayBuffer_ApiInternalToExternal() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(isolate, 1024, backing_store_initialization_mode::kZeroInitialized);
    CheckInternalFieldsAreZero_ArrayBuffer(ab);
    let _cmp = CmpEQImpl_i32_usize(
        1024,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == ab->ByteLength()");
    InvokeMajorGC(CcTest::heap());
    let mut backing_store = Externalize(ab);
    let _backing_store = rt::guard(&raw mut backing_store);
    let _cmp = CmpEQImpl_i32_usize(1024, BackingStore::ByteLength(backing_store.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"1024 == backing_store->ByteLength()");
    let data = BackingStore::Data(backing_store.op_arrow()) as *mut u8;
    rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"ab".as_ptr())),
            Local_Value::new_ArrayBuffer(ab)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let mut result = CompileRun(c"ab.byteLength".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        1024,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"var u8 = new Uint8Array(ab);u8[0] = 0xFF;u8[1] = 0xAA;u8.length".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        1024,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == result->Int32Value(env.local()).FromJust()");
    let _cmp = CmpEQImpl_i32_u8(0xFF, *data.add(0));
    rt::check!(_cmp, V8_Fatal, c"0xFF == data[0]");
    let _cmp = CmpEQImpl_i32_u8(0xAA, *data.add(1));
    rt::check!(_cmp, V8_Fatal, c"0xAA == data[1]");
    *data.add(0) = 0xCC;
    *data.add(1) = 0x11;
    result = CompileRun(c"u8[0] + u8[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xDD,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDD == result->Int32Value(env.local()).FromJust()");
}

pub static register_ArrayBuffer_ApiInternalToExternal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_ApiInternalToExternal() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_ApiInternalToExternal.p(),
        Some(TestArrayBuffer_ApiInternalToExternal),
        c"ArrayBuffer_ApiInternalToExternal".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_ApiInternalToExternal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_ApiInternalToExternal() {
    CcTest::ctor(
        register_test_ArrayBuffer_ApiInternalToExternal.p(),
        Some(TestArrayBuffer_ApiInternalToExternal),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ApiInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_ApiInternalToExternal.p());
}

pub unsafe fn TestArrayBuffer_ApiMaybeNew() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Reasonable-sized ArrayBuffer.
    let mut maybe_ab = ArrayBuffer::MaybeNew(isolate, 1024, backing_store_initialization_mode::kZeroInitialized);
    rt::check!(!maybe_ab.IsEmpty(), V8_Fatal, c"!maybe_ab.IsEmpty()");
    let ab = Local_ArrayBuffer::Cast_ArrayBuffer(MaybeLocal_ArrayBuffer::ToLocalChecked(&raw mut maybe_ab));
    CheckInternalFieldsAreZero_ArrayBuffer(ab);
    let _cmp = CmpEQImpl_i32_usize(
        1024,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == ab->ByteLength()");
    InvokeMajorGC(CcTest::heap());
    let mut backing_store = Externalize(ab);
    let _backing_store = rt::guard(&raw mut backing_store);
    let _cmp = CmpEQImpl_i32_usize(1024, BackingStore::ByteLength(backing_store.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"1024 == backing_store->ByteLength()");
    let data = BackingStore::Data(backing_store.op_arrow()) as *mut u8;
    rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"ab".as_ptr())),
            Local_Value::new_ArrayBuffer(ab)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let result = CompileRun(c"ab.byteLength".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        1024,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == result->Int32Value(env.local()).FromJust()");
    let maybe_ab_2 =
        ArrayBuffer::MaybeNew(isolate, *kUnreasonableSize.p(), backing_store_initialization_mode::kZeroInitialized);
    rt::check!(maybe_ab_2.IsEmpty(), V8_Fatal, c"maybe_ab_2.IsEmpty()");
}

pub static register_ArrayBuffer_ApiMaybeNew: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_ApiMaybeNew() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_ApiMaybeNew.p(),
        Some(TestArrayBuffer_ApiMaybeNew),
        c"ArrayBuffer_ApiMaybeNew".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_ApiMaybeNew: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_ApiMaybeNew() {
    CcTest::ctor(
        register_test_ArrayBuffer_ApiMaybeNew.p(),
        Some(TestArrayBuffer_ApiMaybeNew),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ApiMaybeNew".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_ApiMaybeNew.p());
}

// Limits the max size of each allocation, but doesn't limit the
// total allocation size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedAllocator {
    pub base: ArrayBuffer_Allocator,
    pub limit_: usize,
    pub underlying_allocator_: *mut ArrayBuffer_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedAllocator_vtable {
    pub destroy: unsafe fn(*mut RestrictedAllocator),
    pub delete: unsafe fn(*mut RestrictedAllocator),
    pub Allocate: unsafe fn(*mut RestrictedAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut RestrictedAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut RestrictedAllocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const RestrictedAllocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut RestrictedAllocator) -> *mut PageAllocator,
}

impl rt::Destroy for RestrictedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RestrictedAllocator) { RestrictedAllocator::dtor(this) }
}

pub static RestrictedAllocator_VTABLE: rt::Const<(rt::VTable<RestrictedAllocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RestrictedAllocator_vtable {
            destroy: RestrictedAllocator::dtor,
            delete: |p0| unsafe {
                RestrictedAllocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: RestrictedAllocator::Allocate,
            AllocateUninitialized: RestrictedAllocator::AllocateUninitialized,
            Free: RestrictedAllocator::Free,
            MaxAllocationSize: RestrictedAllocator::MaxAllocationSize,
            GetPageAllocator: |p0| unsafe { ArrayBuffer_Allocator::GetPageAllocator(p0 as *mut ArrayBuffer_Allocator) },
        },
    },));

impl RestrictedAllocator {
    #[inline]
    pub unsafe fn new(limit: usize) -> Self {
        let mut this = Self {
            base: ArrayBuffer_Allocator::new(),
            limit_: limit,
            underlying_allocator_: ArrayBuffer_Allocator::NewDefaultAllocator(),
        };
        this.base.vptr = &raw const RestrictedAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).underlying_allocator_.is_null() {
            ((**((*this).underlying_allocator_ as *const *const ArrayBuffer_Allocator_vtable)).delete)(
                (*this).underlying_allocator_,
            );
        }
        ArrayBuffer_Allocator::dtor(this as *mut ArrayBuffer_Allocator);
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**((*this).underlying_allocator_ as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(
            (*this).underlying_allocator_,
            length,
        )
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        ((**((*this).underlying_allocator_ as *const *const ArrayBuffer_Allocator_vtable)).AllocateUninitialized)(
            (*this).underlying_allocator_,
            length,
        )
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        ((**((*this).underlying_allocator_ as *const *const ArrayBuffer_Allocator_vtable)).Free)(
            (*this).underlying_allocator_,
            data,
            length,
        );
    }

    #[inline]
    pub unsafe fn MaxAllocationSize(this: *const Self) -> usize { (*this).limit_ }
}

pub unsafe fn TestArrayBuffer_MaxSize() {
    let mut allocator = RestrictedAllocator::new(32768);
    let _allocator = rt::guard(&raw mut allocator);
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = &raw mut allocator as *mut ArrayBuffer_Allocator;
    let isolate = Isolate::New(create_params);
    Isolate::Enter(isolate);
    {
        let heap =
            crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
        let gc_count = Heap::gc_count(heap);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut context = rt::room!(LocalContext);
        LocalContext::ctor_Isolate_ptr(
            &raw mut context,
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _context = rt::guard(&raw mut context);
        // OK size.
        let maybe_ab = ArrayBuffer::MaybeNew(isolate, 32768, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(!maybe_ab.IsEmpty(), V8_Fatal, c"!maybe_ab.IsEmpty()");
        // OK size.
        let maybe_ab2 = ArrayBuffer::MaybeNew(isolate, 32768, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(!maybe_ab2.IsEmpty(), V8_Fatal, c"!maybe_ab2.IsEmpty()");
        // Too big.
        let maybe_ab3 = ArrayBuffer::MaybeNew(isolate, 32769, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(maybe_ab3.IsEmpty(), V8_Fatal, c"maybe_ab3.IsEmpty()");
        let _cmp = CmpEQImpl_GCEpoch_ref_GCEpoch_ref(gc_count, Heap::gc_count(heap));
        rt::check!(_cmp, V8_Fatal, c"gc_count == heap->gc_count()");
    }
    Isolate::Exit(isolate);
    Isolate::Dispose(isolate);
}

pub static register_test_ArrayBuffer_MaxSize: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_MaxSize() {
    CcTest::ctor(
        register_test_ArrayBuffer_MaxSize.p(),
        Some(TestArrayBuffer_MaxSize),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_MaxSize".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_MaxSize.p());
}

// Limits the total allocated size of array buffer backings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TotalAllocator {
    pub base: ArrayBuffer_Allocator,
    pub limit_: usize,
    pub remaining_: atomic_usize,
    pub underlying_allocator_: *mut ArrayBuffer_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TotalAllocator_vtable {
    pub destroy: unsafe fn(*mut TotalAllocator),
    pub delete: unsafe fn(*mut TotalAllocator),
    pub Allocate: unsafe fn(*mut TotalAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut TotalAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut TotalAllocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const TotalAllocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut TotalAllocator) -> *mut PageAllocator,
}

impl rt::Destroy for TotalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TotalAllocator) { TotalAllocator::dtor(this) }
}

pub static TotalAllocator_VTABLE: rt::Const<(rt::VTable<TotalAllocator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TotalAllocator_vtable {
        destroy: TotalAllocator::dtor,
        delete: |p0| unsafe {
            TotalAllocator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: TotalAllocator::Allocate,
        AllocateUninitialized: TotalAllocator::AllocateUninitialized,
        Free: TotalAllocator::Free,
        MaxAllocationSize: TotalAllocator::MaxAllocationSize,
        GetPageAllocator: |p0| unsafe { ArrayBuffer_Allocator::GetPageAllocator(p0 as *mut ArrayBuffer_Allocator) },
    },
},));

impl TotalAllocator {
    #[inline]
    pub unsafe fn new(limit: usize) -> Self {
        let mut this = Self {
            base: ArrayBuffer_Allocator::new(),
            limit_: limit,
            remaining_: atomic_usize::new_usize(limit),
            underlying_allocator_: ArrayBuffer_Allocator::NewDefaultAllocator(),
        };
        this.base.vptr = &raw const TotalAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            __atomic_base_usize_0::load(&raw const (*this).remaining_.base.base, memory_order_seq_cst)
                == (*this).limit_,
            V8_Fatal,
            c"remaining_.load() == limit_"
        );
        if !(*this).underlying_allocator_.is_null() {
            ((**((*this).underlying_allocator_ as *const *const ArrayBuffer_Allocator_vtable)).delete)(
                (*this).underlying_allocator_,
            );
        }
        ArrayBuffer_Allocator::dtor(this as *mut ArrayBuffer_Allocator);
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length > __atomic_base_usize_0::load(&raw const (*this).remaining_.base.base, memory_order_seq_cst) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        let result: *mut rt::c_void = ((**((*this).underlying_allocator_
            as *const *const ArrayBuffer_Allocator_vtable))
            .Allocate)((*this).underlying_allocator_, length);
        Self::Update(this, 0usize.wrapping_sub(length) as isize);
        result
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length > __atomic_base_usize_0::load(&raw const (*this).remaining_.base.base, memory_order_seq_cst) {
            return std::ptr::null_mut::<rt::c_void>();
        }
        let result: *mut rt::c_void = ((**((*this).underlying_allocator_
            as *const *const ArrayBuffer_Allocator_vtable))
            .AllocateUninitialized)((*this).underlying_allocator_, length);
        Self::Update(this, 0usize.wrapping_sub(length) as isize);
        result
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        Self::Update(this, length as isize);
        ((**((*this).underlying_allocator_ as *const *const ArrayBuffer_Allocator_vtable)).Free)(
            (*this).underlying_allocator_,
            data,
            length,
        );
    }

    #[inline]
    pub unsafe fn MaxAllocationSize(this: *const Self) -> usize { (*this).limit_ }

    #[inline]
    pub unsafe fn Update(this: *mut Self, difference: isize) {
        loop {
            let mut previous =
                __atomic_base_usize_0::load(&raw const (*this).remaining_.base.base, memory_order_seq_cst);
            let next: usize = previous.wrapping_add(difference as usize);
            let success = __atomic_base_usize_0::compare_exchange_weak(
                &raw mut (*this).remaining_.base.base,
                &raw mut previous,
                next,
                memory_order_seq_cst,
            );
            if success {
                return;
            }
        }
    }
}

pub unsafe fn TestArrayBuffer_TotalSize() {
    let mut allocator = TotalAllocator::new(32768);
    let _allocator = rt::guard(&raw mut allocator);
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    (*create_params).array_buffer_allocator = &raw mut allocator as *mut ArrayBuffer_Allocator;
    let mut isolate = Isolate::New(create_params);
    Isolate::Enter(isolate);
    {
        let heap =
            crate::src::execution::isolate::Isolate::heap(isolate as *mut crate::src::execution::isolate::Isolate);
        let gc_count = Heap::gc_count(heap);
        let _scope = rt::scoped(HandleScope::new(isolate));
        let mut context = rt::room!(LocalContext);
        LocalContext::ctor_Isolate_ptr(
            &raw mut context,
            isolate,
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local_ObjectTemplate::new(),
            Local_Value::new(),
        );
        let _context = rt::guard(&raw mut context);
        // When some allocation below fails, we need to invoke GC without stack,
        // otherwise some objects may not be reclaimed because of conservative
        // stack scanning (CSS). Objects that are to be retained from this GC must
        // be placed in the array of globals, as CSS is disabled.
        let mut no_stack_scanning = rt::room!(DisableConservativeStackScanningScopeForTesting);
        DisableConservativeStackScanningScopeForTesting::ctor(&raw mut no_stack_scanning, heap);
        let _no_stack_scanning = rt::guard(&raw mut no_stack_scanning);
        let mut globals = vector_Global_ArrayBuffer::new();
        let _globals = rt::guard(&raw mut globals);
        // Too big.
        let maybe_ab1 = ArrayBuffer::MaybeNew(isolate, 32769, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(maybe_ab1.IsEmpty(), V8_Fatal, c"maybe_ab1.IsEmpty()");
        // Too big shared.
        let maybe_sab =
            SharedArrayBuffer::MaybeNew(isolate, 32769, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(maybe_sab.IsEmpty(), V8_Fatal, c"maybe_sab.IsEmpty()");
        // Too big backing store.
        let mut backing_store = ArrayBuffer::NewBackingStore_Isolate_ptr(
            isolate,
            32769,
            backing_store_initialization_mode::kZeroInitialized,
            backing_store_on_failure_mode::kReturnNull,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        rt::check!(!backing_store.to_bool(), V8_Fatal, c"!backing_store");
        // Too big shared backing store.
        let mut shared_backing_store = SharedArrayBuffer::NewBackingStore_Isolate_ptr(
            isolate,
            32769,
            backing_store_initialization_mode::kZeroInitialized,
            backing_store_on_failure_mode::kReturnNull,
        );
        let _shared_backing_store = rt::guard(&raw mut shared_backing_store);
        rt::check!(!shared_backing_store.to_bool(), V8_Fatal, c"!shared_backing_store");
        // Take half size.
        let mut maybe_ab2 = ArrayBuffer::MaybeNew(isolate, 16384, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(!maybe_ab2.IsEmpty(), V8_Fatal, c"!maybe_ab2.IsEmpty()");
        vector_Global_ArrayBuffer::emplace_back_Isolate_ptr_ref_ddba(
            &raw mut globals,
            &raw mut isolate,
            &mut MaybeLocal_ArrayBuffer::ToLocalChecked(&raw mut maybe_ab2),
        );
        let _cmp = CmpEQImpl_GCEpoch_ref_GCEpoch_ref(gc_count, Heap::gc_count(heap));
        rt::check!(_cmp, V8_Fatal, c"gc_count == heap->gc_count()");
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            // Take second half size.
            let maybe_ab3 = ArrayBuffer::MaybeNew(isolate, 16384, backing_store_initialization_mode::kZeroInitialized);
            rt::check!(!maybe_ab3.IsEmpty(), V8_Fatal, c"!maybe_ab3.IsEmpty()");
            // Fails because of total size
            let maybe_ab4 = ArrayBuffer::MaybeNew(isolate, 16384, backing_store_initialization_mode::kZeroInitialized);
            rt::check!(maybe_ab4.IsEmpty(), V8_Fatal, c"maybe_ab4.IsEmpty()");
        }
        // We exit the inner scope and the last array buffer can be GCed.
        // Take second half size again.
        let mut maybe_ab5 = ArrayBuffer::MaybeNew(isolate, 16384, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(!maybe_ab5.IsEmpty(), V8_Fatal, c"!maybe_ab5.IsEmpty()");
        vector_Global_ArrayBuffer::emplace_back_Isolate_ptr_ref_ddba(
            &raw mut globals,
            &raw mut isolate,
            &mut MaybeLocal_ArrayBuffer::ToLocalChecked(&raw mut maybe_ab5),
        );
        let _cmp = CmpLTImpl_GCEpoch_ref_GCEpoch_ref(gc_count, Heap::gc_count(heap));
        rt::check!(_cmp, V8_Fatal, c"gc_count < heap->gc_count()");
        // Fails because of total size
        let maybe_ab6 = ArrayBuffer::MaybeNew(isolate, 16384, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(maybe_ab6.IsEmpty(), V8_Fatal, c"maybe_ab6.IsEmpty()");
    }
    Isolate::Exit(isolate);
    Isolate::Dispose(isolate);
}

pub static register_test_ArrayBuffer_TotalSize: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_TotalSize() {
    CcTest::ctor(
        register_test_ArrayBuffer_TotalSize.p(),
        Some(TestArrayBuffer_TotalSize),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_TotalSize".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_TotalSize.p());
}

pub unsafe fn TestArrayBuffer_JSInternalToExternal() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut result = CompileRun(
        c"var ab1 = new ArrayBuffer(2);var u8_a = new Uint8Array(ab1);u8_a[0] = 0xAA;u8_a[1] = 0xFF; u8_a.buffer"
            .as_ptr(),
    );
    let ab1: Local_ArrayBuffer = result.As_ArrayBuffer();
    CheckInternalFieldsAreZero_ArrayBuffer(ab1);
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == ab1->ByteLength()");
    let mut backing_store = Externalize(ab1);
    let _backing_store = rt::guard(&raw mut backing_store);
    result = CompileRun(c"ab1.byteLength".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        2,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"u8_a[0]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xAA,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xAA == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"u8_a[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xFF,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xFF == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"var u8_b = new Uint8Array(ab1);u8_b[0] = 0xBB;u8_a[0]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xBB,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xBB == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"u8_b[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xFF,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xFF == result->Int32Value(env.local()).FromJust()");
    let _cmp = CmpEQImpl_i32_usize(2, BackingStore::ByteLength(backing_store.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"2 == backing_store->ByteLength()");
    let ab1_data = BackingStore::Data(backing_store.op_arrow()) as *mut u8;
    let _cmp = CmpEQImpl_i32_u8(0xBB, *ab1_data.add(0));
    rt::check!(_cmp, V8_Fatal, c"0xBB == ab1_data[0]");
    let _cmp = CmpEQImpl_i32_u8(0xFF, *ab1_data.add(1));
    rt::check!(_cmp, V8_Fatal, c"0xFF == ab1_data[1]");
    *ab1_data.add(0) = 0xCC;
    *ab1_data.add(1) = 0x11;
    result = CompileRun(c"u8_a[0] + u8_a[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xDD,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDD == result->Int32Value(env.local()).FromJust()");
}

pub static register_ArrayBuffer_JSInternalToExternal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_JSInternalToExternal() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_JSInternalToExternal.p(),
        Some(TestArrayBuffer_JSInternalToExternal),
        c"ArrayBuffer_JSInternalToExternal".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_JSInternalToExternal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_JSInternalToExternal() {
    CcTest::ctor(
        register_test_ArrayBuffer_JSInternalToExternal.p(),
        Some(TestArrayBuffer_JSInternalToExternal),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_JSInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_JSInternalToExternal.p());
}

pub unsafe fn TestArrayBuffer_DisableDetach() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(isolate, 100, backing_store_initialization_mode::kZeroInitialized);
    rt::check!(
        ArrayBufferBase::IsDetachable(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        V8_Fatal,
        c"ab->IsDetachable()"
    );
    let buf = Utils::OpenDirectHandle_ArrayBuffer_ptr(Local_ArrayBuffer::op_deref(&raw const ab), false);
    JSArrayBuffer::set_is_detachable(buf.op_arrow().op_arrow().op_arrow(), false);
    rt::check!(
        !ArrayBufferBase::IsDetachable(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        V8_Fatal,
        c"!ab->IsDetachable()"
    );
}

pub static register_ArrayBuffer_DisableDetach: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_DisableDetach() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_DisableDetach.p(),
        Some(TestArrayBuffer_DisableDetach),
        c"ArrayBuffer_DisableDetach".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_DisableDetach: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_DisableDetach() {
    CcTest::ctor(
        register_test_ArrayBuffer_DisableDetach.p(),
        Some(TestArrayBuffer_DisableDetach),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DisableDetach".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_DisableDetach.p());
}

pub unsafe fn TestArrayBuffer_DetachingApi() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let buffer = ArrayBuffer::New_usize(isolate, 1024, backing_store_initialization_mode::kZeroInitialized);
    let u8a = CreateAndCheck_Uint8Array_1(buffer, 1, 1023);
    let u8c = CreateAndCheck_Uint8ClampedArray_1(buffer, 1, 1023);
    let i8a = CreateAndCheck_Int8Array_1(buffer, 1, 1023);
    let u16a = CreateAndCheck_Uint16Array_2(buffer, 2, 511);
    let i16a = CreateAndCheck_Int16Array_2(buffer, 2, 511);
    let u32a = CreateAndCheck_Uint32Array_4(buffer, 4, 255);
    let i32a = CreateAndCheck_Int32Array_4(buffer, 4, 255);
    let f32a = CreateAndCheck_Float32Array_4(buffer, 4, 255);
    let f64a = CreateAndCheck_Float64Array_8(buffer, 8, 127);
    let dv = DataView::New(Local_ArrayBufferBase::new_ArrayBuffer(buffer), 1, 1023);
    CheckInternalFieldsAreZero_ArrayBufferView(Local_ArrayBufferView::new_DataView(dv));
    let _cmp = CmpEQImpl_i32_usize(
        1,
        ArrayBufferView::ByteOffset(Local_DataView::op_arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1 == dv->ByteOffset()");
    let _cmp = CmpEQImpl_i32_usize(
        1023,
        ArrayBufferView::ByteLength(Local_DataView::op_arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, V8_Fatal, c"1023 == dv->ByteLength()");
    &mut rt::scoped(Externalize(buffer)).0 as *mut __Cr_shared_ptr_BackingStore_e6e27;
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const buffer), Local_Value::new()).Check();
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const buffer) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == buffer->ByteLength()");
    CheckIsDetached(Local_TypedArray::new_Uint8Array(u8a));
    CheckIsDetached(Local_TypedArray::new_Uint8ClampedArray(u8c));
    CheckIsDetached(Local_TypedArray::new_Int8Array(i8a));
    CheckIsDetached(Local_TypedArray::new_Uint16Array(u16a));
    CheckIsDetached(Local_TypedArray::new_Int16Array(i16a));
    CheckIsDetached(Local_TypedArray::new_Uint32Array(u32a));
    CheckIsDetached(Local_TypedArray::new_Int32Array(i32a));
    CheckIsDetached(Local_TypedArray::new_Float32Array(f32a));
    CheckIsDetached(Local_TypedArray::new_Float64Array(f64a));
    CheckDataViewIsDetached(dv);
}

pub static register_ArrayBuffer_DetachingApi: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_DetachingApi() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_DetachingApi.p(),
        Some(TestArrayBuffer_DetachingApi),
        c"ArrayBuffer_DetachingApi".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_DetachingApi: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_DetachingApi() {
    CcTest::ctor(
        register_test_ArrayBuffer_DetachingApi.p(),
        Some(TestArrayBuffer_DetachingApi),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachingApi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_DetachingApi.p());
}

pub unsafe fn TestArrayBuffer_DetachingScript() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    CompileRun(c"var ab = new ArrayBuffer(1024);var u8a = new Uint8Array(ab, 1, 1023);var u8c = new Uint8ClampedArray(ab, 1, 1023);var i8a = new Int8Array(ab, 1, 1023);var u16a = new Uint16Array(ab, 2, 511);var i16a = new Int16Array(ab, 2, 511);var u32a = new Uint32Array(ab, 4, 255);var i32a = new Int32Array(ab, 4, 255);var f32a = new Float32Array(ab, 4, 255);var f64a = new Float64Array(ab, 8, 127);var dv = new DataView(ab, 1, 1023);".as_ptr());
    let ab: Local_ArrayBuffer = CompileRun(c"ab".as_ptr()).As_ArrayBuffer();
    let dv: Local_DataView = CompileRun(c"dv".as_ptr()).As_DataView();
    &mut rt::scoped(Externalize(ab)).0 as *mut __Cr_shared_ptr_BackingStore_e6e27;
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const ab), Local_Value::new()).Check();
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab->ByteLength()");
    let _cmp = CmpEQImpl_i32_i32(0, v8_run_int32value(v8_compile(c"ab.byteLength".as_ptr())));
    rt::check!(_cmp, V8_Fatal, c"0 == v8_run_int32value(v8_compile(\"ab.byteLength\"))");
    CheckIsTypedArrayVarDetached(c"u8a".as_ptr());
    CheckIsTypedArrayVarDetached(c"u8c".as_ptr());
    CheckIsTypedArrayVarDetached(c"i8a".as_ptr());
    CheckIsTypedArrayVarDetached(c"u16a".as_ptr());
    CheckIsTypedArrayVarDetached(c"i16a".as_ptr());
    CheckIsTypedArrayVarDetached(c"u32a".as_ptr());
    CheckIsTypedArrayVarDetached(c"i32a".as_ptr());
    CheckIsTypedArrayVarDetached(c"f32a".as_ptr());
    CheckIsTypedArrayVarDetached(c"f64a".as_ptr());
    {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch = rt::guard(&raw mut try_catch);
        CompileRun(c"dv.byteLength == 0 ".as_ptr());
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    {
        let mut try_catch = rt::room!(TryCatch);
        TryCatch::ctor(&raw mut try_catch, isolate);
        let _try_catch_2 = rt::guard(&raw mut try_catch);
        CompileRun(c"dv.byteOffset == 0".as_ptr());
        rt::check!(TryCatch::HasCaught(&raw const try_catch), V8_Fatal, c"try_catch.HasCaught()");
    }
    CheckDataViewIsDetached(dv);
}

pub static register_ArrayBuffer_DetachingScript: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_DetachingScript() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_DetachingScript.p(),
        Some(TestArrayBuffer_DetachingScript),
        c"ArrayBuffer_DetachingScript".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_DetachingScript: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_DetachingScript() {
    CcTest::ctor(
        register_test_ArrayBuffer_DetachingScript.p(),
        Some(TestArrayBuffer_DetachingScript),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachingScript".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_DetachingScript.p());
}

pub unsafe fn TestArrayBuffer_WasDetached() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(isolate, 0, backing_store_initialization_mode::kZeroInitialized);
    rt::check!(
        !ArrayBufferBase::WasDetached(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        V8_Fatal,
        c"!ab->WasDetached()"
    );
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const ab), Local_Value::new()).Check();
    rt::check!(
        ArrayBufferBase::WasDetached(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        V8_Fatal,
        c"ab->WasDetached()"
    );
}

pub static register_ArrayBuffer_WasDetached: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_WasDetached() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_WasDetached.p(),
        Some(TestArrayBuffer_WasDetached),
        c"ArrayBuffer_WasDetached".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_WasDetached: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_WasDetached() {
    CcTest::ctor(
        register_test_ArrayBuffer_WasDetached.p(),
        Some(TestArrayBuffer_WasDetached),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_WasDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_WasDetached.p());
}

pub unsafe fn TestArrayBuffer_NonDetachableWasDetached() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    CompileRun(c"\n    var wasmMemory = new WebAssembly.Memory({initial: 1, maximum: 2});\n  ".as_ptr());
    let non_detachable: Local_ArrayBuffer = CompileRun(c"wasmMemory.buffer".as_ptr()).As_ArrayBuffer();
    rt::check!(
        !ArrayBufferBase::IsDetachable(Local_ArrayBuffer::op_arrow(&raw const non_detachable) as *const ArrayBufferBase),
        V8_Fatal,
        c"!non_detachable->IsDetachable()"
    );
    rt::check!(
        !ArrayBufferBase::WasDetached(Local_ArrayBuffer::op_arrow(&raw const non_detachable) as *const ArrayBufferBase),
        V8_Fatal,
        c"!non_detachable->WasDetached()"
    );
    CompileRun(c"wasmMemory.grow(1)".as_ptr());
    rt::check!(
        !ArrayBufferBase::IsDetachable(Local_ArrayBuffer::op_arrow(&raw const non_detachable) as *const ArrayBufferBase),
        V8_Fatal,
        c"!non_detachable->IsDetachable()"
    );
    rt::check!(
        ArrayBufferBase::WasDetached(Local_ArrayBuffer::op_arrow(&raw const non_detachable) as *const ArrayBufferBase),
        V8_Fatal,
        c"non_detachable->WasDetached()"
    );
}

pub static register_ArrayBuffer_NonDetachableWasDetached: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_NonDetachableWasDetached() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_NonDetachableWasDetached.p(),
        Some(TestArrayBuffer_NonDetachableWasDetached),
        c"ArrayBuffer_NonDetachableWasDetached".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_NonDetachableWasDetached: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_NonDetachableWasDetached() {
    CcTest::ctor(
        register_test_ArrayBuffer_NonDetachableWasDetached.p(),
        Some(TestArrayBuffer_NonDetachableWasDetached),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NonDetachableWasDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_NonDetachableWasDetached.p());
}

pub unsafe fn TestArrayBuffer_ExternalizeEmpty() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(isolate, 2, backing_store_initialization_mode::kZeroInitialized);
    CheckInternalFieldsAreZero_ArrayBuffer(ab);
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == ab->ByteLength()");
    // Externalize the buffer (taking ownership of the backing store memory).
    let mut backing_store = Externalize(ab);
    let _backing_store = rt::guard(&raw mut backing_store);
    let u8a = Uint8Array::New(Local_ArrayBufferBase::new_ArrayBuffer(ab), 0, 0);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_Local_ArrayBufferBase(
            &mut ArrayBufferView::GetBuffer(Local_Uint8Array::op_arrow(&raw const u8a) as *mut ArrayBufferView),
        )];
    }
    let _cmp = CmpEQImpl_i32_usize(2, BackingStore::ByteLength(backing_store.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"2 == backing_store->ByteLength()");
}

pub static register_ArrayBuffer_ExternalizeEmpty: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_ExternalizeEmpty() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_ExternalizeEmpty.p(),
        Some(TestArrayBuffer_ExternalizeEmpty),
        c"ArrayBuffer_ExternalizeEmpty".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_ExternalizeEmpty: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_ExternalizeEmpty() {
    CcTest::ctor(
        register_test_ArrayBuffer_ExternalizeEmpty.p(),
        Some(TestArrayBuffer_ExternalizeEmpty),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ExternalizeEmpty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_ExternalizeEmpty.p());
}

pub unsafe fn TestSharedArrayBuffer_ApiInternalToExternal() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(isolate, 1024, backing_store_initialization_mode::kZeroInitialized);
    CheckInternalFieldsAreZero_SharedArrayBuffer(ab);
    let _cmp = CmpEQImpl_i32_usize(
        1024,
        ArrayBufferBase::ByteLength(Local_SharedArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == ab->ByteLength()");
    InvokeMajorGC(CcTest::heap());
    let mut backing_store = Externalize_Local_SharedArrayBuffer(ab);
    let _backing_store = rt::guard(&raw mut backing_store);
    let _cmp = CmpEQImpl_i32_usize(1024, BackingStore::ByteLength(backing_store.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"1024 == backing_store->ByteLength()");
    let data = BackingStore::Data(backing_store.op_arrow()) as *mut u8;
    rt::check!(!data.is_null(), V8_Fatal, c"(data) != nullptr");
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"ab".as_ptr())),
            Local_Value::new_SharedArrayBuffer(ab)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let mut result = CompileRun(c"ab.byteLength".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        1024,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"var u8 = new Uint8Array(ab);u8[0] = 0xFF;u8[1] = 0xAA;u8.length".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        1024,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == result->Int32Value(env.local()).FromJust()");
    let _cmp = CmpEQImpl_i32_u8(0xFF, *data.add(0));
    rt::check!(_cmp, V8_Fatal, c"0xFF == data[0]");
    let _cmp = CmpEQImpl_i32_u8(0xAA, *data.add(1));
    rt::check!(_cmp, V8_Fatal, c"0xAA == data[1]");
    *data.add(0) = 0xCC;
    *data.add(1) = 0x11;
    result = CompileRun(c"u8[0] + u8[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xDD,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDD == result->Int32Value(env.local()).FromJust()");
}

pub static register_SharedArrayBuffer_ApiInternalToExternal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedArrayBuffer_ApiInternalToExternal() {
    RegisterThreadedTest::ctor(
        register_SharedArrayBuffer_ApiInternalToExternal.p(),
        Some(TestSharedArrayBuffer_ApiInternalToExternal),
        c"SharedArrayBuffer_ApiInternalToExternal".as_ptr(),
    );
}

pub static register_test_SharedArrayBuffer_ApiInternalToExternal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedArrayBuffer_ApiInternalToExternal() {
    CcTest::ctor(
        register_test_SharedArrayBuffer_ApiInternalToExternal.p(),
        Some(TestSharedArrayBuffer_ApiInternalToExternal),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_ApiInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SharedArrayBuffer_ApiInternalToExternal.p());
}

pub unsafe fn TestSharedArrayBuffer_JSInternalToExternal() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut result = CompileRun(
        c"var ab1 = new SharedArrayBuffer(2);var u8_a = new Uint8Array(ab1);u8_a[0] = 0xAA;u8_a[1] = 0xFF; u8_a.buffer"
            .as_ptr(),
    );
    let ab1: Local_SharedArrayBuffer = result.As_SharedArrayBuffer();
    CheckInternalFieldsAreZero_SharedArrayBuffer(ab1);
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferBase::ByteLength(Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == ab1->ByteLength()");
    rt::check!(
        !Value::IsExternal(Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const Value),
        V8_Fatal,
        c"!ab1->IsExternal()"
    );
    let mut backing_store = Externalize_Local_SharedArrayBuffer(ab1);
    let _backing_store = rt::guard(&raw mut backing_store);
    result = CompileRun(c"ab1.byteLength".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        2,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"u8_a[0]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xAA,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xAA == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"u8_a[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xFF,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xFF == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"var u8_b = new Uint8Array(ab1);u8_b[0] = 0xBB;u8_a[0]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xBB,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xBB == result->Int32Value(env.local()).FromJust()");
    result = CompileRun(c"u8_b[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xFF,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xFF == result->Int32Value(env.local()).FromJust()");
    let _cmp = CmpEQImpl_i32_usize(2, BackingStore::ByteLength(backing_store.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"2 == backing_store->ByteLength()");
    let ab1_data = BackingStore::Data(backing_store.op_arrow()) as *mut u8;
    let _cmp = CmpEQImpl_i32_u8(0xBB, *ab1_data.add(0));
    rt::check!(_cmp, V8_Fatal, c"0xBB == ab1_data[0]");
    let _cmp = CmpEQImpl_i32_u8(0xFF, *ab1_data.add(1));
    rt::check!(_cmp, V8_Fatal, c"0xFF == ab1_data[1]");
    *ab1_data.add(0) = 0xCC;
    *ab1_data.add(1) = 0x11;
    result = CompileRun(c"u8_a[0] + u8_a[1]".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0xDD,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0xDD == result->Int32Value(env.local()).FromJust()");
}

pub static register_SharedArrayBuffer_JSInternalToExternal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedArrayBuffer_JSInternalToExternal() {
    RegisterThreadedTest::ctor(
        register_SharedArrayBuffer_JSInternalToExternal.p(),
        Some(TestSharedArrayBuffer_JSInternalToExternal),
        c"SharedArrayBuffer_JSInternalToExternal".as_ptr(),
    );
}

pub static register_test_SharedArrayBuffer_JSInternalToExternal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedArrayBuffer_JSInternalToExternal() {
    CcTest::ctor(
        register_test_SharedArrayBuffer_JSInternalToExternal.p(),
        Some(TestSharedArrayBuffer_JSInternalToExternal),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_JSInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SharedArrayBuffer_JSInternalToExternal.p());
}

pub unsafe fn TestSkipArrayBufferBackingStoreDuringGC() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let this_1 = CcTest::array_buffer_allocator();
    let buffer: *mut rt::c_void = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, 100);
    // Make sure the pointer looks like a heap object
    let address: usize = buffer as usize | kHeapObjectTag as usize;
    let store_ptr = address as *mut rt::c_void;
    let mut backing_store = ArrayBuffer::NewBackingStore(
        store_ptr,
        8,
        TestSkipArrayBufferBackingStoreDuringGC_Lambda::to_fn(&TestSkipArrayBufferBackingStoreDuringGC_Lambda {
            _empty: 0,
        }),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    // Create ArrayBuffer with pointer-that-cannot-be-visited in the backing store
    let ab =
        ArrayBuffer::New(isolate, __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store));
    // Should not crash
    EmptyNewSpaceUsingGC(CcTest::heap());
    InvokeMajorGC(CcTest::heap());
    InvokeMajorGC(CcTest::heap());
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
        store_ptr,
    );
    rt::check!(_cmp, V8_Fatal, c"ab->GetBackingStore()->Data() == store_ptr");
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        store_ptr,
    );
    rt::check!(_cmp, V8_Fatal, c"ab->Data() == store_ptr");
    let this_2 = CcTest::array_buffer_allocator();
    ((**(this_2 as *const *const ArrayBuffer_Allocator_vtable)).Free)(this_2, buffer, 100);
}

pub static register_SkipArrayBufferBackingStoreDuringGC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SkipArrayBufferBackingStoreDuringGC() {
    RegisterThreadedTest::ctor(
        register_SkipArrayBufferBackingStoreDuringGC.p(),
        Some(TestSkipArrayBufferBackingStoreDuringGC),
        c"SkipArrayBufferBackingStoreDuringGC".as_ptr(),
    );
}

pub static register_test_SkipArrayBufferBackingStoreDuringGC: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SkipArrayBufferBackingStoreDuringGC() {
    CcTest::ctor(
        register_test_SkipArrayBufferBackingStoreDuringGC.p(),
        Some(TestSkipArrayBufferBackingStoreDuringGC),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SkipArrayBufferBackingStoreDuringGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SkipArrayBufferBackingStoreDuringGC.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSkipArrayBufferBackingStoreDuringGC_Lambda {
    pub _empty: u8,
}

impl TestSkipArrayBufferBackingStoreDuringGC_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *mut rt::c_void, p2: usize, p3: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), p1, p2, p3);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut rt::c_void, p2: usize, p3: *mut rt::c_void) {}
}

pub unsafe fn TestSkipArrayBufferDuringScavenge() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Make sure the pointer looks like a heap object
    let tmp = Object::New(isolate);
    let store_ptr = ValueHelper::ValueAsAddress_Object(Local_Object::op_deref(&raw const tmp)) as *mut u8;
    let mut backing_store = ArrayBuffer::NewBackingStore(
        store_ptr as *mut rt::c_void,
        8,
        TestSkipArrayBufferDuringScavenge_Lambda::to_fn(&TestSkipArrayBufferDuringScavenge_Lambda { _empty: 0 }),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    InvokeMinorGC(CcTest::heap());
    // Create ArrayBuffer with pointer-that-cannot-be-visited in the backing store
    let ab =
        ArrayBuffer::New(isolate, __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store));
    // Should not crash,
    // i.e. backing store pointer should not be treated as a heap object pointer
    EmptyNewSpaceUsingGC(CcTest::heap());
    let _cmp = CmpEQImpl_void_ptr_u8_ptr(
        BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
        store_ptr,
    );
    rt::check!(_cmp, V8_Fatal, c"ab->GetBackingStore()->Data() == store_ptr");
    let _cmp = CmpEQImpl_void_ptr_u8_ptr(
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        store_ptr,
    );
    rt::check!(_cmp, V8_Fatal, c"ab->Data() == store_ptr");
}

pub static register_SkipArrayBufferDuringScavenge: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SkipArrayBufferDuringScavenge() {
    RegisterThreadedTest::ctor(
        register_SkipArrayBufferDuringScavenge.p(),
        Some(TestSkipArrayBufferDuringScavenge),
        c"SkipArrayBufferDuringScavenge".as_ptr(),
    );
}

pub static register_test_SkipArrayBufferDuringScavenge: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SkipArrayBufferDuringScavenge() {
    CcTest::ctor(
        register_test_SkipArrayBufferDuringScavenge.p(),
        Some(TestSkipArrayBufferDuringScavenge),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SkipArrayBufferDuringScavenge".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SkipArrayBufferDuringScavenge.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSkipArrayBufferDuringScavenge_Lambda {
    pub _empty: u8,
}

impl TestSkipArrayBufferDuringScavenge_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *mut rt::c_void, p2: usize, p3: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), p1, p2, p3);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut rt::c_void, usize, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut rt::c_void, p2: usize, p3: *mut rt::c_void) {}
}

pub unsafe fn TestRegress1006600() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = CompileRunChecked(isolate, c"new ArrayBuffer()".as_ptr());
    for i in 0..ArrayBufferBase::kEmbedderFieldCount {
        rt::check!(Object::GetAlignedPointerFromInternalField(Local_Object::op_arrow(&ab.As_Object()), i, kEmbedderDataTypeTagDefault).is_null(), V8_Fatal, c"(ab.As<v8::Object>()->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)) == nullptr");
    }
}

pub static register_Regress1006600: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_Regress1006600() {
    RegisterThreadedTest::ctor(register_Regress1006600.p(), Some(TestRegress1006600), c"Regress1006600".as_ptr());
}

pub static register_test_Regress1006600: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_Regress1006600() {
    CcTest::ctor(
        register_test_Regress1006600.p(),
        Some(TestRegress1006600),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"Regress1006600".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_Regress1006600.p());
}

pub unsafe fn TestArrayBuffer_NewBackingStore() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut backing_store = __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(
        &mut rt::scoped(ArrayBuffer::NewBackingStore_Isolate_ptr(
            isolate,
            100,
            backing_store_initialization_mode::kZeroInitialized,
            backing_store_on_failure_mode::kOutOfMemory,
        ))
        .0,
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    rt::check!(!BackingStore::IsShared(backing_store.op_arrow()), V8_Fatal, c"!backing_store->IsShared()");
    rt::check!(
        !BackingStore::IsResizableByUserJavaScript(backing_store.op_arrow()),
        V8_Fatal,
        c"!backing_store->IsResizableByUserJavaScript()"
    );
    let ab = ArrayBuffer::New(
        isolate,
        __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(backing_store),
    );
    let _cmp = CmpEQImpl_BackingStore_ptr_8582(
        backing_store.get(),
        rt::scoped(
            ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase),
        )
        .0
        .get(),
    );
    rt::check!(_cmp, V8_Fatal, c"backing_store.get() == ab->GetBackingStore().get()");
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        BackingStore::Data(backing_store.op_arrow()),
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"backing_store->Data() == ab->Data()");
}

pub static register_ArrayBuffer_NewBackingStore: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_NewBackingStore() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_NewBackingStore.p(),
        Some(TestArrayBuffer_NewBackingStore),
        c"ArrayBuffer_NewBackingStore".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_NewBackingStore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_NewBackingStore() {
    CcTest::ctor(
        register_test_ArrayBuffer_NewBackingStore.p(),
        Some(TestArrayBuffer_NewBackingStore),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_NewBackingStore.p());
}

pub unsafe fn TestArrayBuffer_NewResizableBackingStore() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut backing_store = __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(
        &mut rt::scoped(ArrayBuffer::NewResizableBackingStore(32, 1024)).0,
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    rt::check!(!BackingStore::IsShared(backing_store.op_arrow()), V8_Fatal, c"!backing_store->IsShared()");
    rt::check!(
        BackingStore::IsResizableByUserJavaScript(backing_store.op_arrow()),
        V8_Fatal,
        c"backing_store->IsResizableByUserJavaScript()"
    );
    let _cmp = CmpEQImpl_i32_usize(1024, BackingStore::MaxByteLength(backing_store.op_arrow()));
    rt::check!(_cmp, V8_Fatal, c"1024 == backing_store->MaxByteLength()");
    let ab = ArrayBuffer::New(
        isolate,
        __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(backing_store),
    );
    let _cmp = CmpEQImpl_BackingStore_ptr_8582(
        backing_store.get(),
        rt::scoped(
            ArrayBufferBase::GetBackingStore(Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase),
        )
        .0
        .get(),
    );
    rt::check!(_cmp, V8_Fatal, c"backing_store.get() == ab->GetBackingStore().get()");
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        BackingStore::Data(backing_store.op_arrow()),
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"backing_store->Data() == ab->Data()");
    let _cmp = CmpEQImpl_usize_usize(
        BackingStore::MaxByteLength(backing_store.op_arrow()),
        ArrayBufferBase::MaxByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"backing_store->MaxByteLength() == ab->MaxByteLength()");
}

pub static register_ArrayBuffer_NewResizableBackingStore: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_NewResizableBackingStore() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_NewResizableBackingStore.p(),
        Some(TestArrayBuffer_NewResizableBackingStore),
        c"ArrayBuffer_NewResizableBackingStore".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_NewResizableBackingStore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_NewResizableBackingStore() {
    CcTest::ctor(
        register_test_ArrayBuffer_NewResizableBackingStore.p(),
        Some(TestArrayBuffer_NewResizableBackingStore),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewResizableBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_NewResizableBackingStore.p());
}

pub unsafe fn TestSharedArrayBuffer_NewBackingStore() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut backing_store = __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(
        &mut rt::scoped(SharedArrayBuffer::NewBackingStore_Isolate_ptr(
            isolate,
            100,
            backing_store_initialization_mode::kZeroInitialized,
            backing_store_on_failure_mode::kOutOfMemory,
        ))
        .0,
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    rt::check!(BackingStore::IsShared(backing_store.op_arrow()), V8_Fatal, c"backing_store->IsShared()");
    rt::check!(
        !BackingStore::IsResizableByUserJavaScript(backing_store.op_arrow()),
        V8_Fatal,
        c"!backing_store->IsResizableByUserJavaScript()"
    );
    let ab = SharedArrayBuffer::New(
        isolate,
        __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(backing_store),
    );
    let _cmp = CmpEQImpl_BackingStore_ptr_8582(
        backing_store.get(),
        rt::scoped(ArrayBufferBase::GetBackingStore(
            Local_SharedArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .get(),
    );
    rt::check!(_cmp, V8_Fatal, c"backing_store.get() == ab->GetBackingStore().get()");
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        BackingStore::Data(backing_store.op_arrow()),
        ArrayBufferBase::Data(Local_SharedArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"backing_store->Data() == ab->Data()");
}

pub static register_SharedArrayBuffer_NewBackingStore: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_SharedArrayBuffer_NewBackingStore() {
    RegisterThreadedTest::ctor(
        register_SharedArrayBuffer_NewBackingStore.p(),
        Some(TestSharedArrayBuffer_NewBackingStore),
        c"SharedArrayBuffer_NewBackingStore".as_ptr(),
    );
}

pub static register_test_SharedArrayBuffer_NewBackingStore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedArrayBuffer_NewBackingStore() {
    CcTest::ctor(
        register_test_SharedArrayBuffer_NewBackingStore.p(),
        Some(TestSharedArrayBuffer_NewBackingStore),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SharedArrayBuffer_NewBackingStore.p());
}

pub unsafe fn TestSharedArrayBuffer_NewBackingStore_Unreasonable() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut backing_store = SharedArrayBuffer::NewBackingStore_Isolate_ptr(
        isolate,
        *kUnreasonableSize.p(),
        backing_store_initialization_mode::kZeroInitialized,
        backing_store_on_failure_mode::kReturnNull,
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    rt::check!(!backing_store.to_bool(), V8_Fatal, c"!backing_store");
}

pub static register_SharedArrayBuffer_NewBackingStore_Unreasonable: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_SharedArrayBuffer_NewBackingStore_Unreasonable() {
    RegisterThreadedTest::ctor(
        register_SharedArrayBuffer_NewBackingStore_Unreasonable.p(),
        Some(TestSharedArrayBuffer_NewBackingStore_Unreasonable),
        c"SharedArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
    );
}

pub static register_test_SharedArrayBuffer_NewBackingStore_Unreasonable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedArrayBuffer_NewBackingStore_Unreasonable() {
    CcTest::ctor(
        register_test_SharedArrayBuffer_NewBackingStore_Unreasonable.p(),
        Some(TestSharedArrayBuffer_NewBackingStore_Unreasonable),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SharedArrayBuffer_NewBackingStore_Unreasonable.p());
}

pub unsafe fn TestArrayBuffer_NewBackingStore_Unreasonable() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut backing_store = ArrayBuffer::NewBackingStore_Isolate_ptr(
        isolate,
        *kUnreasonableSize.p(),
        backing_store_initialization_mode::kZeroInitialized,
        backing_store_on_failure_mode::kReturnNull,
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    rt::check!(!backing_store.to_bool(), V8_Fatal, c"!backing_store");
}

pub static register_ArrayBuffer_NewBackingStore_Unreasonable: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_NewBackingStore_Unreasonable() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_NewBackingStore_Unreasonable.p(),
        Some(TestArrayBuffer_NewBackingStore_Unreasonable),
        c"ArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_NewBackingStore_Unreasonable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_NewBackingStore_Unreasonable() {
    CcTest::ctor(
        register_test_ArrayBuffer_NewBackingStore_Unreasonable.p(),
        Some(TestArrayBuffer_NewBackingStore_Unreasonable),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_NewBackingStore_Unreasonable.p());
}

pub static backing_store_custom_data: rt::Global<*mut rt::c_void> = rt::Global::new(std::ptr::null_mut::<rt::c_void>());

pub static backing_store_custom_length: rt::Global<usize> = rt::Global::new(0);

pub static backing_store_custom_called: rt::Global<bool> = rt::Global::new(false);

pub const backing_store_custom_deleter_data: isize = 1234567;

pub unsafe fn BackingStoreCustomDeleter(data: *mut rt::c_void, length: usize, deleter_data: *mut rt::c_void) {
    rt::check!(!*backing_store_custom_called.p(), V8_Fatal, c"!backing_store_custom_called");
    let _cmp = CmpEQImpl_void_ptr_void_ptr(*backing_store_custom_data.p(), data);
    rt::check!(_cmp, V8_Fatal, c"backing_store_custom_data == data");
    let _cmp = CmpEQImpl_usize_usize(*backing_store_custom_length.p(), length);
    rt::check!(_cmp, V8_Fatal, c"backing_store_custom_length == length");
    let _cmp = CmpEQImpl_isize_isize(backing_store_custom_deleter_data, deleter_data as usize as isize);
    rt::check!(_cmp, V8_Fatal, c"backing_store_custom_deleter_data == reinterpret_cast<intptr_t>(deleter_data)");
    let this_1 = CcTest::array_buffer_allocator();
    ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Free)(this_1, data, length);
    *backing_store_custom_called.p() = true;
}

pub unsafe fn TestArrayBuffer_NewBackingStore_CustomDeleter() {
    // Create and destroy a backing store.
    *backing_store_custom_called.p() = false;
    let this_1 = CcTest::array_buffer_allocator();
    *backing_store_custom_data.p() = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, 100);
    *backing_store_custom_length.p() = 100;
    &mut rt::scoped(ArrayBuffer::NewBackingStore(
        *backing_store_custom_data.p(),
        *backing_store_custom_length.p(),
        Some(BackingStoreCustomDeleter),
        backing_store_custom_deleter_data as usize as *mut rt::c_void,
    ))
    .0 as *mut __Cr_unique_ptr_BackingStore_0847e;
    rt::check!(*backing_store_custom_called.p(), V8_Fatal, c"backing_store_custom_called");
}

pub static register_test_ArrayBuffer_NewBackingStore_CustomDeleter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_NewBackingStore_CustomDeleter() {
    CcTest::ctor(
        register_test_ArrayBuffer_NewBackingStore_CustomDeleter.p(),
        Some(TestArrayBuffer_NewBackingStore_CustomDeleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_CustomDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_NewBackingStore_CustomDeleter.p());
}

pub unsafe fn TestSharedArrayBuffer_NewBackingStore_CustomDeleter() {
    // Create and destroy a backing store.
    *backing_store_custom_called.p() = false;
    let this_1 = CcTest::array_buffer_allocator();
    *backing_store_custom_data.p() = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, 100);
    *backing_store_custom_length.p() = 100;
    &mut rt::scoped(SharedArrayBuffer::NewBackingStore(
        *backing_store_custom_data.p(),
        *backing_store_custom_length.p(),
        Some(BackingStoreCustomDeleter),
        backing_store_custom_deleter_data as usize as *mut rt::c_void,
    ))
    .0 as *mut __Cr_unique_ptr_BackingStore_0847e;
    rt::check!(*backing_store_custom_called.p(), V8_Fatal, c"backing_store_custom_called");
}

pub static register_test_SharedArrayBuffer_NewBackingStore_CustomDeleter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedArrayBuffer_NewBackingStore_CustomDeleter() {
    CcTest::ctor(
        register_test_SharedArrayBuffer_NewBackingStore_CustomDeleter.p(),
        Some(TestSharedArrayBuffer_NewBackingStore_CustomDeleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore_CustomDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SharedArrayBuffer_NewBackingStore_CustomDeleter.p());
}

pub unsafe fn TestArrayBuffer_NewBackingStore_EmptyDeleter() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let size: usize = 100;
    let this_1 = CcTest::array_buffer_allocator();
    let buffer: *mut rt::c_void = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, size);
    let mut backing_store = ArrayBuffer::NewBackingStore(
        buffer,
        size,
        Some(BackingStore::EmptyDeleter),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    let external_memory_before =
        ExternalMemoryAccounter::GetTotalAmountOfExternalAllocatedMemoryForTesting(isolate) as usize;
    ArrayBuffer::New(isolate, __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store));
    let external_memory_after =
        ExternalMemoryAccounter::GetTotalAmountOfExternalAllocatedMemoryForTesting(isolate) as usize;
    let _cmp = CmpGEImpl_usize_usize(external_memory_before, external_memory_after);
    rt::check!(_cmp, V8_Fatal, c"external_memory_before >= external_memory_after");
    let this_2 = CcTest::array_buffer_allocator();
    ((**(this_2 as *const *const ArrayBuffer_Allocator_vtable)).Free)(this_2, buffer, size);
}

pub static register_test_ArrayBuffer_NewBackingStore_EmptyDeleter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_NewBackingStore_EmptyDeleter() {
    CcTest::ctor(
        register_test_ArrayBuffer_NewBackingStore_EmptyDeleter.p(),
        Some(TestArrayBuffer_NewBackingStore_EmptyDeleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_EmptyDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_NewBackingStore_EmptyDeleter.p());
}

pub unsafe fn TestSharedArrayBuffer_NewBackingStore_EmptyDeleter() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let size: usize = 100;
    let this_1 = CcTest::array_buffer_allocator();
    let buffer: *mut rt::c_void = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, size);
    let mut backing_store = SharedArrayBuffer::NewBackingStore(
        buffer,
        size,
        Some(BackingStore::EmptyDeleter),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    let external_memory_before =
        ExternalMemoryAccounter::GetTotalAmountOfExternalAllocatedMemoryForTesting(isolate) as usize;
    SharedArrayBuffer::New(isolate, __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store));
    let external_memory_after =
        ExternalMemoryAccounter::GetTotalAmountOfExternalAllocatedMemoryForTesting(isolate) as usize;
    let _cmp = CmpGEImpl_usize_usize(external_memory_before, external_memory_after);
    rt::check!(_cmp, V8_Fatal, c"external_memory_before >= external_memory_after");
    let this_2 = CcTest::array_buffer_allocator();
    ((**(this_2 as *const *const ArrayBuffer_Allocator_vtable)).Free)(this_2, buffer, size);
}

pub static register_test_SharedArrayBuffer_NewBackingStore_EmptyDeleter: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedArrayBuffer_NewBackingStore_EmptyDeleter() {
    CcTest::ctor(
        register_test_SharedArrayBuffer_NewBackingStore_EmptyDeleter.p(),
        Some(TestSharedArrayBuffer_NewBackingStore_EmptyDeleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore_EmptyDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SharedArrayBuffer_NewBackingStore_EmptyDeleter.p());
}

pub unsafe fn TestBackingStore_NotShared() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(isolate, 8, backing_store_initialization_mode::kZeroInitialized);
    rt::check!(
        !BackingStore::IsShared(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"!ab->GetBackingStore()->IsShared()"
    );
    rt::check!(
        !BackingStore::IsShared(
            rt::scoped(ArrayBuffer::NewBackingStore_Isolate_ptr(
                isolate,
                8,
                backing_store_initialization_mode::kZeroInitialized,
                backing_store_on_failure_mode::kOutOfMemory
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"!v8::ArrayBuffer::NewBackingStore(isolate, 8)->IsShared()"
    );
    *backing_store_custom_called.p() = false;
    let this_1 = CcTest::array_buffer_allocator();
    *backing_store_custom_data.p() = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, 100);
    *backing_store_custom_length.p() = 100;
    rt::check!(!BackingStore::IsShared(rt::scoped(ArrayBuffer::NewBackingStore(*backing_store_custom_data.p(), *backing_store_custom_length.p(), Some(BackingStoreCustomDeleter), backing_store_custom_deleter_data as usize as *mut rt::c_void)).0.op_arrow()), V8_Fatal, c"!v8::ArrayBuffer::NewBackingStore( backing_store_custom_data, backing_store_custom_length, BackingStoreCustomDeleter, reinterpret_cast<void*>(backing_store_custom_deleter_data)) ->IsShared()");
}

pub static register_BackingStore_NotShared: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_BackingStore_NotShared() {
    RegisterThreadedTest::ctor(
        register_BackingStore_NotShared.p(),
        Some(TestBackingStore_NotShared),
        c"BackingStore_NotShared".as_ptr(),
    );
}

pub static register_test_BackingStore_NotShared: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BackingStore_NotShared() {
    CcTest::ctor(
        register_test_BackingStore_NotShared.p(),
        Some(TestBackingStore_NotShared),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_NotShared".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BackingStore_NotShared.p());
}

pub unsafe fn TestBackingStore_Shared() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::New_usize(isolate, 8, backing_store_initialization_mode::kZeroInitialized);
    rt::check!(
        BackingStore::IsShared(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_SharedArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"ab->GetBackingStore()->IsShared()"
    );
    rt::check!(
        BackingStore::IsShared(
            rt::scoped(SharedArrayBuffer::NewBackingStore_Isolate_ptr(
                isolate,
                8,
                backing_store_initialization_mode::kZeroInitialized,
                backing_store_on_failure_mode::kOutOfMemory
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"v8::SharedArrayBuffer::NewBackingStore(isolate, 8)->IsShared()"
    );
    *backing_store_custom_called.p() = false;
    let this_1 = CcTest::array_buffer_allocator();
    *backing_store_custom_data.p() = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, 100);
    *backing_store_custom_length.p() = 100;
    rt::check!(BackingStore::IsShared(rt::scoped(SharedArrayBuffer::NewBackingStore(*backing_store_custom_data.p(), *backing_store_custom_length.p(), Some(BackingStoreCustomDeleter), backing_store_custom_deleter_data as usize as *mut rt::c_void)).0.op_arrow()), V8_Fatal, c"v8::SharedArrayBuffer::NewBackingStore( backing_store_custom_data, backing_store_custom_length, BackingStoreCustomDeleter, reinterpret_cast<void*>(backing_store_custom_deleter_data)) ->IsShared()");
}

pub static register_BackingStore_Shared: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_BackingStore_Shared() {
    RegisterThreadedTest::ctor(
        register_BackingStore_Shared.p(),
        Some(TestBackingStore_Shared),
        c"BackingStore_Shared".as_ptr(),
    );
}

pub static register_test_BackingStore_Shared: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BackingStore_Shared() {
    CcTest::ctor(
        register_test_BackingStore_Shared.p(),
        Some(TestBackingStore_Shared),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_Shared".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BackingStore_Shared.p());
}

pub unsafe fn TestArrayBuffer_NewBackingStore_NullData() {
    // This test creates a BackingStore with nullptr as data. The test then
    // creates an ArrayBuffer and a TypedArray from this BackingStore. Writing
    // into that TypedArray at index 0 is expected to be a no-op, reading from
    // that TypedArray at index 0 should result in the default value '0'.
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut backing_store = ArrayBuffer::NewBackingStore(
        std::ptr::null_mut::<rt::c_void>(),
        0,
        Some(BackingStore::EmptyDeleter),
        std::ptr::null_mut::<rt::c_void>(),
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    let buffer =
        ArrayBuffer::New(isolate, __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store));
    rt::check!(
        Maybe_bool::FromJust(&mut Object::Set_Local_Context_Local_Value_Local_Value(
            Local_Object::op_arrow(&Context::Global(LocalContext::op_arrow(&raw mut env))),
            LocalContext::local(&raw const env),
            Local_Value::new_String_(v8_str(c"buffer".as_ptr())),
            Local_Value::new_ArrayBuffer(buffer)
        )),
        V8_Fatal,
        c"env->Global()->Set(env.local(), v8_str(\"buffer\"), buffer).FromJust()"
    );
    let result = CompileRunChecked(isolate, c"const view = new Int32Array(buffer);view[0] = 14;view[0];".as_ptr());
    let _cmp = CmpEQImpl_i32_i32(
        0,
        Maybe_i32::FromJust(&mut Value::Int32Value(
            Local_Value::op_arrow(&raw const result),
            LocalContext::local(&raw const env),
        )),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == result->Int32Value(env.local()).FromJust()");
}

pub static register_ArrayBuffer_NewBackingStore_NullData: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_NewBackingStore_NullData() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_NewBackingStore_NullData.p(),
        Some(TestArrayBuffer_NewBackingStore_NullData),
        c"ArrayBuffer_NewBackingStore_NullData".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_NewBackingStore_NullData: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_NewBackingStore_NullData() {
    CcTest::ctor(
        register_test_ArrayBuffer_NewBackingStore_NullData.p(),
        Some(TestArrayBuffer_NewBackingStore_NullData),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_NullData".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_NewBackingStore_NullData.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyAllocator {
    pub base: ArrayBuffer_Allocator,
    pub allocator_: unique_ptr_Allocator,
    pub allocation_count_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyAllocator_vtable {
    pub destroy: unsafe fn(*mut DummyAllocator),
    pub delete: unsafe fn(*mut DummyAllocator),
    pub Allocate: unsafe fn(*mut DummyAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut DummyAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut DummyAllocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const DummyAllocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut DummyAllocator) -> *mut PageAllocator,
}

pub static DummyAllocator_VTABLE: rt::Const<(rt::VTable<DummyAllocator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DummyAllocator_vtable {
        destroy: DummyAllocator::dtor,
        delete: |p0| unsafe {
            DummyAllocator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: DummyAllocator::Allocate,
        AllocateUninitialized: DummyAllocator::AllocateUninitialized,
        Free: DummyAllocator::Free,
        MaxAllocationSize: |p0| unsafe { ArrayBuffer_Allocator::MaxAllocationSize(p0 as *const ArrayBuffer_Allocator) },
        GetPageAllocator: |p0| unsafe { ArrayBuffer_Allocator::GetPageAllocator(p0 as *mut ArrayBuffer_Allocator) },
    },
},));

impl DummyAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ArrayBuffer_Allocator::new(),
            allocator_: unique_ptr_Allocator::new_default_delete_Allocator_0_Allocator_ptr(
                ArrayBuffer_Allocator::NewDefaultAllocator(),
            ),
            allocation_count_: 0,
        };
        this.base.vptr = &raw const DummyAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        let _cmp = CmpEQImpl_usize_i32(Self::allocation_count(this), 0);
        rt::check!(_cmp, V8_Fatal, c"allocation_count() == 0");
        unique_ptr_Allocator::dtor(&raw mut (*this).allocator_);
        ArrayBuffer_Allocator::dtor(this as *mut ArrayBuffer_Allocator);
    }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        (*this).allocation_count_ = (*this).allocation_count_.wrapping_add(1);
        let this_1 = (*this).allocator_.op_arrow();
        ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, length)
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        (*this).allocation_count_ = (*this).allocation_count_.wrapping_add(1);
        let this_1 = (*this).allocator_.op_arrow();
        ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).AllocateUninitialized)(this_1, length)
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        (*this).allocation_count_ = (*this).allocation_count_.wrapping_sub(1);
        let this_1 = (*this).allocator_.op_arrow();
        ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Free)(this_1, data, length);
    }

    #[inline]
    pub unsafe fn allocation_count(this: *const Self) -> usize { (*this).allocation_count_ }
}

pub unsafe fn TestBackingStore_HoldAllocatorAlive_UntilIsolateShutdown() {
    let mut allocator = make_shared_DummyAllocator_0();
    let _allocator = rt::guard(&raw mut allocator);
    let mut allocator_weak = weak_ptr_DummyAllocator::new_DummyAllocator_0(allocator);
    let _allocator_weak = rt::guard(&raw mut allocator_weak);
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    __Cr_shared_ptr_Allocator_b4011::op_assign_DummyAllocator_0(
        &raw mut (*create_params).array_buffer_allocator_shared,
        allocator,
    );
    let isolate = Isolate::New(create_params);
    Isolate::Enter(isolate);
    shared_ptr_DummyAllocator::reset(&raw mut allocator);
    __Cr_shared_ptr_Allocator_b4011::reset(&raw mut (*create_params).array_buffer_allocator_shared);
    rt::check!(!allocator_weak.expired(), V8_Fatal, c"!allocator_weak.expired()");
    let _cmp = CmpEQImpl_usize_i32(
        DummyAllocator::allocation_count(
            rt::scoped(weak_ptr_DummyAllocator::lock(&raw const allocator_weak)).0.op_arrow(),
        ),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"allocator_weak.lock()->allocation_count() == 0");
    {
        // Create an ArrayBuffer and do not garbage collect it. This should make
        // the allocator be released automatically once the Isolate is disposed.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(
            &raw mut context_scope,
            Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
        let _context_scope = rt::guard(&raw mut context_scope);
        ArrayBuffer::New_usize(isolate, 8, backing_store_initialization_mode::kZeroInitialized);
        rt::check!(!allocator_weak.expired(), V8_Fatal, c"!allocator_weak.expired()");
        let _cmp = CmpEQImpl_usize_i32(
            DummyAllocator::allocation_count(
                rt::scoped(weak_ptr_DummyAllocator::lock(&raw const allocator_weak)).0.op_arrow(),
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"allocator_weak.lock()->allocation_count() == 1");
    }
    Isolate::Exit(isolate);
    Isolate::Dispose(isolate);
    rt::check!(allocator_weak.expired(), V8_Fatal, c"allocator_weak.expired()");
}

pub static register_test_BackingStore_HoldAllocatorAlive_UntilIsolateShutdown: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_BackingStore_HoldAllocatorAlive_UntilIsolateShutdown() {
    CcTest::ctor(
        register_test_BackingStore_HoldAllocatorAlive_UntilIsolateShutdown.p(),
        Some(TestBackingStore_HoldAllocatorAlive_UntilIsolateShutdown),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_HoldAllocatorAlive_UntilIsolateShutdown".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BackingStore_HoldAllocatorAlive_UntilIsolateShutdown.p());
}

pub unsafe fn TestBackingStore_HoldAllocatorAlive_AfterIsolateShutdown() {
    let mut allocator = make_shared_DummyAllocator_0();
    let _allocator = rt::guard(&raw mut allocator);
    let mut allocator_weak = weak_ptr_DummyAllocator::new_DummyAllocator_0(allocator);
    let _allocator_weak = rt::guard(&raw mut allocator_weak);
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    __Cr_shared_ptr_Allocator_b4011::op_assign_DummyAllocator_0(
        &raw mut (*create_params).array_buffer_allocator_shared,
        allocator,
    );
    let isolate = Isolate::New(create_params);
    Isolate::Enter(isolate);
    shared_ptr_DummyAllocator::reset(&raw mut allocator);
    __Cr_shared_ptr_Allocator_b4011::reset(&raw mut (*create_params).array_buffer_allocator_shared);
    rt::check!(!allocator_weak.expired(), V8_Fatal, c"!allocator_weak.expired()");
    let _cmp = CmpEQImpl_usize_i32(
        DummyAllocator::allocation_count(
            rt::scoped(weak_ptr_DummyAllocator::lock(&raw const allocator_weak)).0.op_arrow(),
        ),
        0,
    );
    rt::check!(_cmp, V8_Fatal, c"allocator_weak.lock()->allocation_count() == 0");
    let mut backing_store = __Cr_shared_ptr_BackingStore_e6e27::new();
    let _backing_store = rt::guard(&raw mut backing_store);
    {
        // Create an ArrayBuffer and do not garbage collect it. This should make
        // the allocator be released automatically once the Isolate is disposed.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        let mut context_scope = rt::room!(Context_Scope);
        Context_Scope::ctor(
            &raw mut context_scope,
            Context::New(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal_ObjectTemplate::new(),
                MaybeLocal_Value::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
            ),
        );
        let _context_scope = rt::guard(&raw mut context_scope);
        let ab = ArrayBuffer::New_usize(isolate, 8, backing_store_initialization_mode::kZeroInitialized);
        __Cr_shared_ptr_BackingStore_e6e27::op_assign(
            &raw mut backing_store,
            &mut rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0,
        );
    }
    Isolate::Exit(isolate);
    Isolate::Dispose(isolate);
    rt::check!(!allocator_weak.expired(), V8_Fatal, c"!allocator_weak.expired()");
    let _cmp = CmpEQImpl_usize_i32(
        DummyAllocator::allocation_count(
            rt::scoped(weak_ptr_DummyAllocator::lock(&raw const allocator_weak)).0.op_arrow(),
        ),
        1,
    );
    rt::check!(_cmp, V8_Fatal, c"allocator_weak.lock()->allocation_count() == 1");
    __Cr_shared_ptr_BackingStore_e6e27::reset(&raw mut backing_store);
    rt::check!(allocator_weak.expired(), V8_Fatal, c"allocator_weak.expired()");
}

pub static register_test_BackingStore_HoldAllocatorAlive_AfterIsolateShutdown: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_BackingStore_HoldAllocatorAlive_AfterIsolateShutdown() {
    CcTest::ctor(
        register_test_BackingStore_HoldAllocatorAlive_AfterIsolateShutdown.p(),
        Some(TestBackingStore_HoldAllocatorAlive_AfterIsolateShutdown),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_HoldAllocatorAlive_AfterIsolateShutdown".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BackingStore_HoldAllocatorAlive_AfterIsolateShutdown.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullptrAllocator {
    pub base: ArrayBuffer_Allocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullptrAllocator_vtable {
    pub destroy: unsafe fn(*mut NullptrAllocator),
    pub delete: unsafe fn(*mut NullptrAllocator),
    pub Allocate: unsafe fn(*mut NullptrAllocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut NullptrAllocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut NullptrAllocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const NullptrAllocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut NullptrAllocator) -> *mut PageAllocator,
}

pub static NullptrAllocator_VTABLE: rt::Const<(rt::VTable<NullptrAllocator_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NullptrAllocator_vtable {
        destroy: NullptrAllocator::dtor,
        delete: |p0| unsafe {
            NullptrAllocator::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Allocate: NullptrAllocator::Allocate,
        AllocateUninitialized: NullptrAllocator::AllocateUninitialized,
        Free: NullptrAllocator::Free,
        MaxAllocationSize: |p0| unsafe { ArrayBuffer_Allocator::MaxAllocationSize(p0 as *const ArrayBuffer_Allocator) },
        GetPageAllocator: |p0| unsafe { ArrayBuffer_Allocator::GetPageAllocator(p0 as *mut ArrayBuffer_Allocator) },
    },
},));

impl NullptrAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ArrayBuffer_Allocator::new() };
        this.base.vptr = &raw const NullptrAllocator_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ArrayBuffer_Allocator::dtor(this as *mut ArrayBuffer_Allocator); }

    #[inline]
    pub unsafe fn Allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        let _cmp = CmpEQImpl_usize_i32(length, 0);
        rt::check!(_cmp, V8_Fatal, c"length == 0");
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn AllocateUninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        let _cmp = CmpEQImpl_usize_i32(length, 0);
        rt::check!(_cmp, V8_Fatal, c"length == 0");
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn Free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        let _cmp = CmpEQImpl_void_ptr_mutrtcvoid(data, std::ptr::null_mut::<rt::c_void>());
        rt::check!(_cmp, V8_Fatal, c"data == nullptr");
    }
}

pub unsafe fn TestBackingStore_ReleaseAllocator_NullptrBackingStore() {
    let mut allocator = make_shared_NullptrAllocator_0();
    let _allocator = rt::guard(&raw mut allocator);
    let mut allocator_weak = weak_ptr_NullptrAllocator::new_NullptrAllocator_0(allocator);
    let _allocator_weak = rt::guard(&raw mut allocator_weak);
    rt::large!(create_params, Isolate_CreateParams);
    Isolate_CreateParams::ctor(create_params);
    let _create_params = rt::guard(create_params);
    __Cr_shared_ptr_Allocator_b4011::op_assign_NullptrAllocator_0(
        &raw mut (*create_params).array_buffer_allocator_shared,
        allocator,
    );
    let isolate = Isolate::New(create_params);
    Isolate::Enter(isolate);
    shared_ptr_NullptrAllocator::reset(&raw mut allocator);
    __Cr_shared_ptr_Allocator_b4011::reset(&raw mut (*create_params).array_buffer_allocator_shared);
    rt::check!(!allocator_weak.expired(), V8_Fatal, c"!allocator_weak.expired()");
    {
        let mut backing_store = __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(
            &mut rt::scoped(ArrayBuffer::NewBackingStore_Isolate_ptr(
                isolate,
                0,
                backing_store_initialization_mode::kZeroInitialized,
                backing_store_on_failure_mode::kOutOfMemory,
            ))
            .0,
        );
        let _backing_store = rt::guard(&raw mut backing_store);
        // This should release a reference to the allocator, even though the
        // buffer is empty/nullptr.
        __Cr_shared_ptr_BackingStore_e6e27::reset(&raw mut backing_store);
    }
    Isolate::Exit(isolate);
    Isolate::Dispose(isolate);
    rt::check!(allocator_weak.expired(), V8_Fatal, c"allocator_weak.expired()");
}

pub static register_test_BackingStore_ReleaseAllocator_NullptrBackingStore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_BackingStore_ReleaseAllocator_NullptrBackingStore() {
    CcTest::ctor(
        register_test_BackingStore_ReleaseAllocator_NullptrBackingStore.p(),
        Some(TestBackingStore_ReleaseAllocator_NullptrBackingStore),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_ReleaseAllocator_NullptrBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_BackingStore_ReleaseAllocator_NullptrBackingStore.p());
}

pub unsafe fn TestArrayBuffer_Resizable() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let rab: Local_ArrayBuffer = CompileRun(TestArrayBuffer_Resizable_rab_source.p() as *const i8).As_ArrayBuffer();
    rt::check!(
        BackingStore::IsResizableByUserJavaScript(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const rab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"rab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = CmpEQImpl_i32_usize(
        32,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const rab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"32 == rab->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        1024,
        ArrayBufferBase::MaxByteLength(Local_ArrayBuffer::op_arrow(&raw const rab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == rab->MaxByteLength()");
    let gsab: Local_SharedArrayBuffer =
        CompileRun(TestArrayBuffer_Resizable_gsab_source.p() as *const i8).As_SharedArrayBuffer();
    rt::check!(
        BackingStore::IsResizableByUserJavaScript(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_SharedArrayBuffer::op_arrow(&raw const gsab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"gsab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = CmpEQImpl_i32_usize(
        32,
        ArrayBufferBase::ByteLength(Local_SharedArrayBuffer::op_arrow(&raw const gsab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"32 == gsab->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        1024,
        ArrayBufferBase::MaxByteLength(Local_SharedArrayBuffer::op_arrow(&raw const gsab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"1024 == gsab->MaxByteLength()");
    let _cmp = CmpEQImpl_usize_usize(
        ArrayBufferBase::MaxByteLength(Local_SharedArrayBuffer::op_arrow(&raw const gsab) as *const ArrayBufferBase),
        BackingStore::MaxByteLength(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_SharedArrayBuffer::op_arrow(&raw const gsab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"gsab->MaxByteLength() == gsab->GetBackingStore()->MaxByteLength()");
}

pub static register_test_ArrayBuffer_Resizable: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_Resizable() {
    CcTest::ctor(
        register_test_ArrayBuffer_Resizable.p(),
        Some(TestArrayBuffer_Resizable),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_Resizable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_Resizable.p());
}

pub static TestArrayBuffer_Resizable_rab_source: rt::Const<[i8; 46]> =
    rt::Const::new(rt::chars(b"new ArrayBuffer(32, { maxByteLength: 1024 });"));

pub static TestArrayBuffer_Resizable_gsab_source: rt::Const<[i8; 52]> =
    rt::Const::new(rt::chars(b"new SharedArrayBuffer(32, { maxByteLength: 1024 });"));

pub unsafe fn TestArrayBuffer_FixedLength() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Fixed-length ArrayBuffers' byte length are equal to their max byte length.
    let ab: Local_ArrayBuffer = CompileRun(c"new ArrayBuffer(32);".as_ptr()).As_ArrayBuffer();
    rt::check!(
        !BackingStore::IsResizableByUserJavaScript(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"!ab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = CmpEQImpl_i32_usize(
        32,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"32 == ab->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        32,
        ArrayBufferBase::MaxByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"32 == ab->MaxByteLength()");
    let _cmp = CmpEQImpl_usize_usize(
        ArrayBufferBase::MaxByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        BackingStore::MaxByteLength(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"ab->MaxByteLength() == ab->GetBackingStore()->MaxByteLength()");
    let sab: Local_SharedArrayBuffer = CompileRun(c"new SharedArrayBuffer(32);".as_ptr()).As_SharedArrayBuffer();
    rt::check!(
        !BackingStore::IsResizableByUserJavaScript(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_SharedArrayBuffer::op_arrow(&raw const sab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow()
        ),
        V8_Fatal,
        c"!sab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = CmpEQImpl_i32_usize(
        32,
        ArrayBufferBase::ByteLength(Local_SharedArrayBuffer::op_arrow(&raw const sab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"32 == sab->ByteLength()");
    let _cmp = CmpEQImpl_i32_usize(
        32,
        ArrayBufferBase::MaxByteLength(Local_SharedArrayBuffer::op_arrow(&raw const sab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"32 == sab->MaxByteLength()");
    let _cmp = CmpEQImpl_usize_usize(
        ArrayBufferBase::MaxByteLength(Local_SharedArrayBuffer::op_arrow(&raw const sab) as *const ArrayBufferBase),
        BackingStore::MaxByteLength(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_SharedArrayBuffer::op_arrow(&raw const sab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"sab->MaxByteLength() == sab->GetBackingStore()->MaxByteLength()");
}

pub static register_test_ArrayBuffer_FixedLength: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_FixedLength() {
    CcTest::ctor(
        register_test_ArrayBuffer_FixedLength.p(),
        Some(TestArrayBuffer_FixedLength),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_FixedLength".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_FixedLength.p());
}

pub unsafe fn TestArrayBuffer_DataApiWithEmptyExternal() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::New_usize(isolate, 0, backing_store_initialization_mode::kZeroInitialized);
    let empty_buffer_ptr = EmptyBackingStoreBuffer();
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        empty_buffer_ptr,
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"empty_buffer_ptr == ab->Data()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab->ByteLength()");
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        empty_buffer_ptr,
        BackingStore::Data(
            rt::scoped(ArrayBufferBase::GetBackingStore(
                Local_ArrayBuffer::op_arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .op_arrow(),
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"empty_buffer_ptr == ab->GetBackingStore()->Data()");
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        empty_buffer_ptr,
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"empty_buffer_ptr == ab->Data()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab->ByteLength()");
    let this_1 = CcTest::array_buffer_allocator();
    let buffer: *mut rt::c_void = ((**(this_1 as *const *const ArrayBuffer_Allocator_vtable)).Allocate)(this_1, 1);
    let mut backing_store =
        ArrayBuffer::NewBackingStore(buffer, 0, Some(BackingStore::EmptyDeleter), std::ptr::null_mut::<rt::c_void>());
    let _backing_store = rt::guard(&raw mut backing_store);
    let ab2 =
        ArrayBuffer::New(isolate, __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store));
    let _cmp = CmpEQImpl_void_ptr_void_ptr(
        buffer,
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"buffer == ab2->Data()");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::ByteLength(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab->ByteLength()");
}

pub static register_ArrayBuffer_DataApiWithEmptyExternal: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

pub unsafe fn start_register_ArrayBuffer_DataApiWithEmptyExternal() {
    RegisterThreadedTest::ctor(
        register_ArrayBuffer_DataApiWithEmptyExternal.p(),
        Some(TestArrayBuffer_DataApiWithEmptyExternal),
        c"ArrayBuffer_DataApiWithEmptyExternal".as_ptr(),
    );
}

pub static register_test_ArrayBuffer_DataApiWithEmptyExternal: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_DataApiWithEmptyExternal() {
    CcTest::ctor(
        register_test_ArrayBuffer_DataApiWithEmptyExternal.p(),
        Some(TestArrayBuffer_DataApiWithEmptyExternal),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DataApiWithEmptyExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_DataApiWithEmptyExternal.p());
}

pub unsafe fn TestArrayBufferViewGetContent(source: *const i8, expected: *mut rt::c_void) {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let view = Local_ArrayBufferView::Cast_Value(CompileRun(source));
    rt::large!(buffer, [u8; 64]);
    let mut storage = span_u8::new_64(buffer);
    storage = ArrayBufferView::GetContents(Local_ArrayBufferView::op_arrow(&raw const view), storage);
    let _cmp = CmpEQImpl_usize_usize(
        ArrayBufferView::ByteLength(Local_ArrayBufferView::op_arrow(&raw const view)),
        storage.size(),
    );
    rt::check!(_cmp, V8_Fatal, c"view->ByteLength() == storage.size()");
    if !expected.is_null() {
        let _cmp = CmpEQImpl_i32_i32(
            0,
            rt::memcmp(
                storage.data() as *const rt::c_void,
                expected,
                ArrayBufferView::ByteLength(Local_ArrayBufferView::op_arrow(&raw const view)),
            ),
        );
        rt::check!(_cmp, V8_Fatal, c"0 == memcmp(storage.data(), expected, view->ByteLength())");
    } else {
        let _cmp = CmpEQImpl_i32_usize(0, storage.size());
        rt::check!(_cmp, V8_Fatal, c"0 == storage.size()");
    }
}

pub unsafe fn TestArrayBufferView_GetContentsSmallUint8() {
    let source: *const i8 = c"new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8, 9])".as_ptr();
    let mut expected: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsSmallUint8: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsSmallUint8() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsSmallUint8.p(),
        Some(TestArrayBufferView_GetContentsSmallUint8),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallUint8".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsSmallUint8.p());
}

pub unsafe fn TestArrayBufferView_GetContentsLargeUint8() {
    let source: *const i8 =
        c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}array".as_ptr();
    rt::large!(expected, [u8; 100]);
    for i in 0..100u8 {
        *(expected as *mut u8).offset(i as isize) = i;
    }
    TestArrayBufferViewGetContent(source, expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsLargeUint8: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsLargeUint8() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsLargeUint8.p(),
        Some(TestArrayBufferView_GetContentsLargeUint8),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeUint8".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsLargeUint8.p());
}

pub unsafe fn TestArrayBufferView_GetContentsUint8View() {
    let source: *const i8 = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new Uint8Array(array.buffer, 70, 9)".as_ptr();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsUint8View: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsUint8View() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsUint8View.p(),
        Some(TestArrayBufferView_GetContentsUint8View),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsUint8View".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsUint8View.p());
}

pub unsafe fn TestArrayBufferView_GetContentsSmallUint32() {
    let source: *const i8 = c"new Uint16Array([1, 2, 3, 4, 5, 6, 7, 8, 9])".as_ptr();
    let mut expected: [u16; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsSmallUint32: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsSmallUint32() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsSmallUint32.p(),
        Some(TestArrayBufferView_GetContentsSmallUint32),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallUint32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsSmallUint32.p());
}

pub unsafe fn TestArrayBufferView_GetContentsLargeUint16() {
    let source: *const i8 =
        c"let array = new Uint16Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}array".as_ptr();
    rt::large!(expected, [u16; 100]);
    for i in 0..100u16 {
        *(expected as *mut u16).offset(i as isize) = i;
    }
    TestArrayBufferViewGetContent(source, expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsLargeUint16: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsLargeUint16() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsLargeUint16.p(),
        Some(TestArrayBufferView_GetContentsLargeUint16),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeUint16".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsLargeUint16.p());
}

pub unsafe fn TestArrayBufferView_GetContentsUint16View() {
    let source: *const i8 = c"let array = new Uint16Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new Uint16Array(array.buffer, 140, 9)".as_ptr();
    let mut expected: [u16; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsUint16View: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsUint16View() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsUint16View.p(),
        Some(TestArrayBufferView_GetContentsUint16View),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsUint16View".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsUint16View.p());
}

pub unsafe fn TestArrayBufferView_GetContentsSmallDataView() {
    let source: *const i8 =
        c"let array = new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8, 9]);new DataView(array.buffer)".as_ptr();
    let mut expected: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsSmallDataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsSmallDataView() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsSmallDataView.p(),
        Some(TestArrayBufferView_GetContentsSmallDataView),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsSmallDataView.p());
}

pub unsafe fn TestArrayBufferView_GetContentsLargeDataView() {
    let source: *const i8 =
        c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(array.buffer)"
            .as_ptr();
    rt::large!(expected, [u8; 100]);
    for i in 0..100u8 {
        *(expected as *mut u8).offset(i as isize) = i;
    }
    TestArrayBufferViewGetContent(source, expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsLargeDataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsLargeDataView() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsLargeDataView.p(),
        Some(TestArrayBufferView_GetContentsLargeDataView),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsLargeDataView.p());
}

pub unsafe fn TestArrayBufferView_GetContentsDataViewWithOffset() {
    let source: *const i8 = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(array.buffer, 70, 9)".as_ptr();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsDataViewWithOffset: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsDataViewWithOffset() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsDataViewWithOffset.p(),
        Some(TestArrayBufferView_GetContentsDataViewWithOffset),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsDataViewWithOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsDataViewWithOffset.p());
}

pub unsafe fn TestArrayBufferView_GetContentsSmallResizableDataView() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(10, {maxByteLength: 20});let array = new Uint8Array(rsab);for (let i = 0; i < 10; ++i) {  array[i] = i;}new DataView(rsab)".as_ptr();
    let mut expected: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsSmallResizableDataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsSmallResizableDataView() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsSmallResizableDataView.p(),
        Some(TestArrayBufferView_GetContentsSmallResizableDataView),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallResizableDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsSmallResizableDataView.p());
}

pub unsafe fn TestArrayBufferView_GetContentsResizableTypedArray() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(8, {maxByteLength: 8});let array = new Uint8Array(rsab);for (let i = 0; i < 8; ++i) {  array[i] = i;};array".as_ptr();
    let mut expected: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsResizableTypedArray: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsResizableTypedArray() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsResizableTypedArray.p(),
        Some(TestArrayBufferView_GetContentsResizableTypedArray),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsResizableTypedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsResizableTypedArray.p());
}

pub unsafe fn TestArrayBufferView_GetContentsLargeResizableDataView() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(100, {maxByteLength: 200});let array = new Uint8Array(rsab);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(rsab)".as_ptr();
    rt::large!(expected, [u8; 100]);
    for i in 0..100u8 {
        *(expected as *mut u8).offset(i as isize) = i;
    }
    TestArrayBufferViewGetContent(source, expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsLargeResizableDataView: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsLargeResizableDataView() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsLargeResizableDataView.p(),
        Some(TestArrayBufferView_GetContentsLargeResizableDataView),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeResizableDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsLargeResizableDataView.p());
}

pub unsafe fn TestArrayBufferView_GetContentsResizableDataViewWithOffset() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(100, {maxByteLength: 200});let array = new Uint8Array(rsab);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(rsab, 70, 9)".as_ptr();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    TestArrayBufferViewGetContent(source, &raw mut expected as *mut rt::c_void);
}

pub static register_test_ArrayBufferView_GetContentsResizableDataViewWithOffset: rt::Global<CcTest> =
    rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsResizableDataViewWithOffset() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsResizableDataViewWithOffset.p(),
        Some(TestArrayBufferView_GetContentsResizableDataViewWithOffset),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsResizableDataViewWithOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsResizableDataViewWithOffset.p());
}

pub unsafe fn TestArrayBufferView_GetContentsDetached() {
    let source: *const i8 = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}const data_view = new DataView(array.buffer);let buffer = array.buffer.transfer();data_view".as_ptr();
    TestArrayBufferViewGetContent(source, std::ptr::null_mut::<rt::c_void>());
}

pub static register_test_ArrayBufferView_GetContentsDetached: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsDetached() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsDetached.p(),
        Some(TestArrayBufferView_GetContentsDetached),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsDetached.p());
}

pub unsafe fn TestArrayBufferView_GetContentsOutOfBounds() {
    let source: *const i8 =
        c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); let ta = new Uint8Array(ab, 2); ab.resize(1); ta"
            .as_ptr();
    TestArrayBufferViewGetContent(source, std::ptr::null_mut::<rt::c_void>());
}

pub static register_test_ArrayBufferView_GetContentsOutOfBounds: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferView_GetContentsOutOfBounds() {
    CcTest::ctor(
        register_test_ArrayBufferView_GetContentsOutOfBounds.p(),
        Some(TestArrayBufferView_GetContentsOutOfBounds),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsOutOfBounds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferView_GetContentsOutOfBounds.p());
}

pub unsafe fn TestArrayBuffer_ImmutableBackingStore() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let mut backing_store = ArrayBuffer::NewBackingStore_Isolate_ptr(
        isolate,
        100,
        backing_store_initialization_mode::kZeroInitialized,
        backing_store_on_failure_mode::kOutOfMemory,
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    rt::check!(backing_store.to_bool(), V8_Fatal, c"backing_store");
    let i_backing_store = backing_store.get() as *mut crate::src::objects::backing_store::BackingStore;
    crate::src::objects::backing_store::BackingStore::set_is_immutable(i_backing_store, true);
    rt::check!(
        *ImmutableFlag::to_bool_ref(&crate::src::objects::backing_store::BackingStore::is_immutable(i_backing_store)),
        V8_Fatal,
        c"i_backing_store->is_immutable()"
    );
    let mut shared_backing_store = __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store);
    let _shared_backing_store = rt::guard(&raw mut shared_backing_store);
    let ab = ArrayBuffer::New(
        isolate,
        __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(shared_backing_store),
    );
    rt::check!(
        ArrayBufferBase::IsImmutable(Local_ArrayBuffer::op_arrow(&raw const ab) as *const ArrayBufferBase),
        V8_Fatal,
        c"ab->IsImmutable()"
    );
}

pub static register_test_ArrayBuffer_ImmutableBackingStore: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_ImmutableBackingStore() {
    CcTest::ctor(
        register_test_ArrayBuffer_ImmutableBackingStore.p(),
        Some(TestArrayBuffer_ImmutableBackingStore),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ImmutableBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_ImmutableBackingStore.p());
}

pub unsafe fn TestArrayBuffer_CopyArrayBufferBytes() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab1 = ArrayBuffer::New_usize(isolate, 6, backing_store_initialization_mode::kZeroInitialized);
    let ab2 = ArrayBuffer::New_usize(isolate, 4, backing_store_initialization_mode::kZeroInitialized);
    rt::memcpy_inline(
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase),
        c"123456".as_ptr() as *const rt::c_void,
        6usize,
    );
    rt::memcpy_inline(
        ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
        c"ABCD".as_ptr() as *const rt::c_void,
        4usize,
    );
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            0,
            Local_ArrayBufferBase::new_ArrayBuffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(0, 0, ab2, 0)");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            6,
            0,
            Local_ArrayBufferBase::new_ArrayBuffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(6, 0, ab2, 6)");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            4,
            Local_ArrayBufferBase::new_ArrayBuffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(0, 4, ab2, 6)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
            c"ABCD".as_ptr() as *const rt::c_void,
            4usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(ab2->Data(), \"ABCD\", 4)");
    let _cmp = CmpEQImpl_i32_usize(
        4,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local_ArrayBufferBase::new_ArrayBuffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1234".as_ptr() as *const rt::c_void,
            4usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(ab2->Data(), \"1234\", 4)");
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local_ArrayBufferBase::new_ArrayBuffer(ab2),
            2,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == ab1->CopyArrayBufferBytes(0, 6, ab2, 2)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_ArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1212".as_ptr() as *const rt::c_void,
            4usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(ab2->Data(), \"1212\", 4)");
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const ab2), Local_Value::new()).Check();
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local_ArrayBufferBase::new_ArrayBuffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)");
    let mut backing_store = ArrayBuffer::NewBackingStore_Isolate_ptr(
        isolate,
        6,
        backing_store_initialization_mode::kZeroInitialized,
        backing_store_on_failure_mode::kOutOfMemory,
    );
    let _backing_store = rt::guard(&raw mut backing_store);
    rt::check!(backing_store.to_bool(), V8_Fatal, c"backing_store");
    let i_backing_store = backing_store.get() as *mut crate::src::objects::backing_store::BackingStore;
    crate::src::objects::backing_store::BackingStore::set_is_immutable(i_backing_store, true);
    rt::check!(
        *ImmutableFlag::to_bool_ref(&crate::src::objects::backing_store::BackingStore::is_immutable(i_backing_store)),
        V8_Fatal,
        c"i_backing_store->is_immutable()"
    );
    let mut shared_backing_store = __Cr_shared_ptr_BackingStore_e6e27::new_BackingStore_1b9f(&raw mut backing_store);
    let _shared_backing_store = rt::guard(&raw mut shared_backing_store);
    let ab3 = ArrayBuffer::New(
        isolate,
        __Cr_shared_ptr_BackingStore_e6e27::__Cr_new_shared_ptr_BackingStore_ref_b2002(shared_backing_store),
    );
    rt::check!(
        ArrayBufferBase::IsImmutable(Local_ArrayBuffer::op_arrow(&raw const ab3) as *const ArrayBufferBase),
        V8_Fatal,
        c"ab3->IsImmutable()"
    );
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_ArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local_ArrayBufferBase::new_ArrayBuffer(ab3),
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(0, 6, ab3, 0)");
}

pub static register_test_ArrayBuffer_CopyArrayBufferBytes: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_CopyArrayBufferBytes() {
    CcTest::ctor(
        register_test_ArrayBuffer_CopyArrayBufferBytes.p(),
        Some(TestArrayBuffer_CopyArrayBufferBytes),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_CopyArrayBufferBytes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_CopyArrayBufferBytes.p());
}

pub unsafe fn TestSharedArrayBuffer_CopyArrayBufferBytes() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab1 = SharedArrayBuffer::New_usize(isolate, 6, backing_store_initialization_mode::kZeroInitialized);
    let ab2 = SharedArrayBuffer::New_usize(isolate, 4, backing_store_initialization_mode::kZeroInitialized);
    rt::memcpy_inline(
        ArrayBufferBase::Data(Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase),
        c"123456".as_ptr() as *const rt::c_void,
        6usize,
    );
    rt::memcpy_inline(
        ArrayBufferBase::Data(Local_SharedArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
        c"ABCD".as_ptr() as *const rt::c_void,
        4usize,
    );
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            0,
            Local_ArrayBufferBase::new_SharedArrayBuffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(0, 0, ab2, 0)");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            6,
            0,
            Local_ArrayBufferBase::new_SharedArrayBuffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(6, 0, ab2, 6)");
    let _cmp = CmpEQImpl_i32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            4,
            Local_ArrayBufferBase::new_SharedArrayBuffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == ab1->CopyArrayBufferBytes(0, 4, ab2, 6)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_SharedArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
            c"ABCD".as_ptr() as *const rt::c_void,
            4usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(ab2->Data(), \"ABCD\", 4)");
    let _cmp = CmpEQImpl_i32_usize(
        4,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local_ArrayBufferBase::new_SharedArrayBuffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"4 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_SharedArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1234".as_ptr() as *const rt::c_void,
            4usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(ab2->Data(), \"1234\", 4)");
    let _cmp = CmpEQImpl_i32_usize(
        2,
        ArrayBufferBase::CopyArrayBufferBytes(
            Local_SharedArrayBuffer::op_arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local_ArrayBufferBase::new_SharedArrayBuffer(ab2),
            2,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"2 == ab1->CopyArrayBufferBytes(0, 6, ab2, 2)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_SharedArrayBuffer::op_arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1212".as_ptr() as *const rt::c_void,
            4usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(ab2->Data(), \"1212\", 4)");
}

pub static register_test_SharedArrayBuffer_CopyArrayBufferBytes: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_SharedArrayBuffer_CopyArrayBufferBytes() {
    CcTest::ctor(
        register_test_SharedArrayBuffer_CopyArrayBufferBytes.p(),
        Some(TestSharedArrayBuffer_CopyArrayBufferBytes),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_CopyArrayBufferBytes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_SharedArrayBuffer_CopyArrayBufferBytes.p());
}

pub unsafe fn TestArrayBuffer_DetachCallback_NonWrapped() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Detaching an unwrapped ArrayBuffer should not trigger the callback.
    Isolate::SetArrayBufferDetachCallback(
        isolate,
        TestArrayBuffer_DetachCallback_NonWrapped_Lambda::to_fn(&TestArrayBuffer_DetachCallback_NonWrapped_Lambda {
            _empty: 0,
        }),
    );
    let unwrapped_ab = ArrayBuffer::New_usize(isolate, 16, backing_store_initialization_mode::kZeroInitialized);
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const unwrapped_ab), Local_Value::new()).Check();
    Isolate::SetArrayBufferDetachCallback(isolate, None);
}

pub static register_test_ArrayBuffer_DetachCallback_NonWrapped: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_DetachCallback_NonWrapped() {
    CcTest::ctor(
        register_test_ArrayBuffer_DetachCallback_NonWrapped.p(),
        Some(TestArrayBuffer_DetachCallback_NonWrapped),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachCallback_NonWrapped".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_DetachCallback_NonWrapped.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBuffer_DetachCallback_NonWrapped_Lambda {
    pub _empty: u8,
}

impl TestArrayBuffer_DetachCallback_NonWrapped_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *mut Isolate, p2: Local_ArrayBuffer) { Self::call(std::ptr::null::<Self>(), p1, p2); }

    pub unsafe fn __invoke_plain(p0: *mut Isolate, p1: usize) { Self::__invoke(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut Isolate, p2: Local_ArrayBuffer) {
        V8_Fatal(c"Check failed: %s.".as_ptr(), rt::va!(c"false".as_ptr()))
    }
}

pub unsafe fn TestArrayBuffer_DetachCallback_Wrapped() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::SetArrayBufferDetachCallback(
        isolate,
        TestArrayBuffer_DetachCallback_Wrapped_Lambda::to_fn(&TestArrayBuffer_DetachCallback_Wrapped_Lambda {
            _empty: 0,
        }),
    );
    // Detaching a wrapped ArrayBuffer should trigger the callback once.
    let wrapped_ab = ArrayBuffer::New_usize(isolate, 16, backing_store_initialization_mode::kZeroInitialized);
    let wrapper = MakeGarbageCollected_Wrapper(CppHeap::GetAllocationHandle(Isolate::GetCppHeap(isolate)));
    Object::Wrap_28416(isolate, &Local_Object::new_ArrayBuffer(wrapped_ab), wrapper as *mut Object_Wrappable);
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const wrapped_ab), Local_Value::new()).Check();
    let _cmp = CmpEQImpl_i32_i32(1, (*wrapper).detach_count);
    rt::check!(_cmp, V8_Fatal, c"1 == wrapper->detach_count");
    // Detaching an already detached ArrayBuffer should not trigger the callback
    // again.
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&raw const wrapped_ab), Local_Value::new()).Check();
    let _cmp = CmpEQImpl_i32_i32(1, (*wrapper).detach_count);
    rt::check!(_cmp, V8_Fatal, c"1 == wrapper->detach_count");
    Isolate::SetArrayBufferDetachCallback(isolate, None);
}

pub static register_test_ArrayBuffer_DetachCallback_Wrapped: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBuffer_DetachCallback_Wrapped() {
    CcTest::ctor(
        register_test_ArrayBuffer_DetachCallback_Wrapped.p(),
        Some(TestArrayBuffer_DetachCallback_Wrapped),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachCallback_Wrapped".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBuffer_DetachCallback_Wrapped.p());
}

impl TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: Object_Wrappable::new(), detach_count: 0 };
        this.base.base.vptr =
            &raw const TestArrayBuffer_DetachCallback_Wrapped_Wrapper_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Object_Wrappable::dtor(this as *mut Object_Wrappable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
    pub base: Object_Wrappable,
    pub detach_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBuffer_DetachCallback_Wrapped_Wrapper_vtable {
    pub destroy: unsafe fn(*mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper),
    pub delete: unsafe fn(*mut TestArrayBuffer_DetachCallback_Wrapped_Wrapper),
    pub GetHumanReadableName: unsafe fn(*const TestArrayBuffer_DetachCallback_Wrapped_Wrapper) -> *const i8,
    pub GetWrapperTypeInfo:
        unsafe fn(*const TestArrayBuffer_DetachCallback_Wrapped_Wrapper) -> *const Object_WrapperTypeInfo,
    pub Trace: unsafe fn(*const TestArrayBuffer_DetachCallback_Wrapped_Wrapper, *mut Visitor),
}

pub static TestArrayBuffer_DetachCallback_Wrapped_Wrapper_VTABLE: rt::Const<(
    rt::VTable<TestArrayBuffer_DetachCallback_Wrapped_Wrapper_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestArrayBuffer_DetachCallback_Wrapped_Wrapper_vtable {
        destroy: TestArrayBuffer_DetachCallback_Wrapped_Wrapper::dtor,
        delete: |p0| unsafe {
            TestArrayBuffer_DetachCallback_Wrapped_Wrapper::dtor(p0);
            GarbageCollected_Wrappable::op_delete(p0 as *mut rt::c_void);
        },
        GetHumanReadableName: |p0| unsafe { Object_Wrappable::GetHumanReadableName(p0 as *const Object_Wrappable) },
        GetWrapperTypeInfo: |p0| unsafe { Object_Wrappable::GetWrapperTypeInfo(p0 as *const Object_Wrappable) },
        Trace: TestArrayBuffer_DetachCallback_Wrapped_Wrapper::Trace,
    },
},));

impl TestArrayBuffer_DetachCallback_Wrapped_Wrapper {
    #[inline]
    pub unsafe fn Trace(this: *const Self, visitor: *mut Visitor) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBuffer_DetachCallback_Wrapped_Lambda {
    pub _empty: u8,
}

impl TestArrayBuffer_DetachCallback_Wrapped_Lambda {
    #[inline]
    pub unsafe fn __invoke(isolate: *mut Isolate, buffer: Local_ArrayBuffer) {
        Self::call(std::ptr::null::<Self>(), isolate, buffer);
    }

    pub unsafe fn __invoke_plain(p0: *mut Isolate, p1: usize) { Self::__invoke(p0, rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Isolate, usize)> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(this: *const Self, isolate: *mut Isolate, buffer: Local_ArrayBuffer) {
        let wrapper = Object::Unwrap_28416_Wrapper(isolate, &Local_Object::new_ArrayBuffer(buffer));
        rt::check!(!wrapper.is_null(), V8_Fatal, c"(wrapper) != nullptr");
        (*wrapper).detach_count = (*wrapper).detach_count.wrapping_add(1);
    }
}

pub unsafe fn TestArrayBufferBase_Methods() {
    let mut env = rt::room!(LocalContext);
    LocalContext::ctor(
        &raw mut env,
        std::ptr::null_mut::<ExtensionConfiguration>(),
        Local_ObjectTemplate::new(),
        Local_Value::new(),
    );
    let _env = rt::guard(&raw mut env);
    let isolate = LocalContext::isolate(&raw const env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab = Local_ArrayBufferBase::new_ArrayBuffer(ArrayBuffer::New_usize(
        isolate,
        8,
        backing_store_initialization_mode::kZeroInitialized,
    ));
    let sab = Local_ArrayBufferBase::new_SharedArrayBuffer(SharedArrayBuffer::New_usize(
        isolate,
        8,
        backing_store_initialization_mode::kZeroInitialized,
    ));
    rt::check!(
        Value::IsArrayBufferBase(Local_ArrayBufferBase::op_arrow(&raw const ab) as *const Value),
        V8_Fatal,
        c"ab->IsArrayBufferBase()"
    );
    rt::check!(
        Value::IsArrayBuffer(Local_ArrayBufferBase::op_arrow(&raw const ab) as *const Value),
        V8_Fatal,
        c"ab->IsArrayBuffer()"
    );
    rt::check!(
        !Value::IsSharedArrayBuffer(Local_ArrayBufferBase::op_arrow(&raw const ab) as *const Value),
        V8_Fatal,
        c"!ab->IsSharedArrayBuffer()"
    );
    rt::check!(
        !ArrayBufferBase::IsShared(Local_ArrayBufferBase::op_arrow(&raw const ab)),
        V8_Fatal,
        c"!ab->IsShared()"
    );
    rt::check!(
        ArrayBufferBase::IsDetachable(Local_ArrayBufferBase::op_arrow(&raw const ab)),
        V8_Fatal,
        c"ab->IsDetachable()"
    );
    rt::check!(
        !ArrayBufferBase::WasDetached(Local_ArrayBufferBase::op_arrow(&raw const ab)),
        V8_Fatal,
        c"!ab->WasDetached()"
    );
    rt::check!(
        !ArrayBufferBase::IsImmutable(Local_ArrayBufferBase::op_arrow(&raw const ab)),
        V8_Fatal,
        c"!ab->IsImmutable()"
    );
    rt::check!(
        !ArrayBufferBase::IsResizableByUserJavaScript(Local_ArrayBufferBase::op_arrow(&raw const ab)),
        V8_Fatal,
        c"!ab->IsResizableByUserJavaScript()"
    );
    let _cmp = CmpEQImpl_u32_usize(8, ArrayBufferBase::ByteLength(Local_ArrayBufferBase::op_arrow(&raw const ab)));
    rt::check!(_cmp, V8_Fatal, c"8u == ab->ByteLength()");
    let _cmp = CmpEQImpl_u32_usize(8, ArrayBufferBase::MaxByteLength(Local_ArrayBufferBase::op_arrow(&raw const ab)));
    rt::check!(_cmp, V8_Fatal, c"8u == ab->MaxByteLength()");
    rt::check!(
        Value::IsArrayBufferBase(Local_ArrayBufferBase::op_arrow(&raw const sab) as *const Value),
        V8_Fatal,
        c"sab->IsArrayBufferBase()"
    );
    rt::check!(
        !Value::IsArrayBuffer(Local_ArrayBufferBase::op_arrow(&raw const sab) as *const Value),
        V8_Fatal,
        c"!sab->IsArrayBuffer()"
    );
    rt::check!(
        Value::IsSharedArrayBuffer(Local_ArrayBufferBase::op_arrow(&raw const sab) as *const Value),
        V8_Fatal,
        c"sab->IsSharedArrayBuffer()"
    );
    rt::check!(
        ArrayBufferBase::IsShared(Local_ArrayBufferBase::op_arrow(&raw const sab)),
        V8_Fatal,
        c"sab->IsShared()"
    );
    rt::check!(
        !ArrayBufferBase::IsDetachable(Local_ArrayBufferBase::op_arrow(&raw const sab)),
        V8_Fatal,
        c"!sab->IsDetachable()"
    );
    rt::check!(
        !ArrayBufferBase::WasDetached(Local_ArrayBufferBase::op_arrow(&raw const sab)),
        V8_Fatal,
        c"!sab->WasDetached()"
    );
    rt::check!(
        !ArrayBufferBase::IsImmutable(Local_ArrayBufferBase::op_arrow(&raw const sab)),
        V8_Fatal,
        c"!sab->IsImmutable()"
    );
    rt::check!(
        !ArrayBufferBase::IsResizableByUserJavaScript(Local_ArrayBufferBase::op_arrow(&raw const sab)),
        V8_Fatal,
        c"!sab->IsResizableByUserJavaScript()"
    );
    let _cmp = CmpEQImpl_u32_usize(8, ArrayBufferBase::ByteLength(Local_ArrayBufferBase::op_arrow(&raw const sab)));
    rt::check!(_cmp, V8_Fatal, c"8u == sab->ByteLength()");
    let _cmp = CmpEQImpl_u32_usize(8, ArrayBufferBase::MaxByteLength(Local_ArrayBufferBase::op_arrow(&raw const sab)));
    rt::check!(_cmp, V8_Fatal, c"8u == sab->MaxByteLength()");
    rt::check!(
        !Value::IsArrayBufferBase(Local_Primitive::op_arrow(&Undefined(isolate)) as *const Value),
        V8_Fatal,
        c"!v8::Undefined(isolate)->IsArrayBufferBase()"
    );
    rt::check!(
        !BackingStore::IsShared(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local_ArrayBufferBase::op_arrow(&raw const ab))).0.op_arrow()
        ),
        V8_Fatal,
        c"!ab->GetBackingStore()->IsShared()"
    );
    rt::check!(
        BackingStore::IsShared(
            rt::scoped(ArrayBufferBase::GetBackingStore(Local_ArrayBufferBase::op_arrow(&raw const sab))).0.op_arrow()
        ),
        V8_Fatal,
        c"sab->GetBackingStore()->IsShared()"
    );
    rt::memcpy_inline(
        ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&raw const ab)),
        c"12345678".as_ptr() as *const rt::c_void,
        8usize,
    );
    let _cmp = CmpEQImpl_u32_usize(
        8,
        ArrayBufferBase::CopyArrayBufferBytes(Local_ArrayBufferBase::op_arrow(&raw const ab), 0, 8, sab, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"8u == ab->CopyArrayBufferBytes(0, 8, sab, 0)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&raw const sab)),
            c"12345678".as_ptr() as *const rt::c_void,
            8usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(sab->Data(), \"12345678\", 8)");
    rt::memcpy_inline(
        ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&raw const sab)),
        c"abcdefgh".as_ptr() as *const rt::c_void,
        8usize,
    );
    let _cmp = CmpEQImpl_u32_usize(
        8,
        ArrayBufferBase::CopyArrayBufferBytes(Local_ArrayBufferBase::op_arrow(&raw const sab), 0, 8, ab, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"8u == sab->CopyArrayBufferBytes(0, 8, ab, 0)");
    let _cmp = CmpEQImpl_i32_i32(
        0,
        rt::memcmp(
            ArrayBufferBase::Data(Local_ArrayBufferBase::op_arrow(&raw const ab)),
            c"abcdefgh".as_ptr() as *const rt::c_void,
            8usize,
        ),
    );
    rt::check!(_cmp, V8_Fatal, c"0 == std::memcmp(ab->Data(), \"abcdefgh\", 8)");
    ArrayBuffer::Detach_Local_Value(Local_ArrayBuffer::op_arrow(&ab.As_ArrayBuffer()), Local_Value::new()).Check();
    rt::check!(
        ArrayBufferBase::WasDetached(Local_ArrayBufferBase::op_arrow(&raw const ab)),
        V8_Fatal,
        c"ab->WasDetached()"
    );
    let _cmp = CmpEQImpl_u32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(Local_ArrayBufferBase::op_arrow(&raw const sab), 0, 8, ab, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == sab->CopyArrayBufferBytes(0, 8, ab, 0)");
    let _cmp = CmpEQImpl_u32_usize(
        0,
        ArrayBufferBase::CopyArrayBufferBytes(Local_ArrayBufferBase::op_arrow(&raw const ab), 0, 8, sab, 0),
    );
    rt::check!(_cmp, V8_Fatal, c"0u == ab->CopyArrayBufferBytes(0, 8, sab, 0)");
}

pub static register_test_ArrayBufferBase_Methods: rt::Global<CcTest> = rt::Global::zeroed();

pub unsafe fn start_register_test_ArrayBufferBase_Methods() {
    CcTest::ctor(
        register_test_ArrayBufferBase_Methods.p(),
        Some(TestArrayBufferBase_Methods),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferBase_Methods".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit(register_test_ArrayBufferBase_Methods.p());
}
