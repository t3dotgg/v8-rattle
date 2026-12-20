// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-array-buffer.cc

use crate::include::v8_maybe;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferAllocator, ArrayBufferBase, ArrayBufferView, BackingStore, DataView, SharedArrayBuffer,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::Destroy;
use crate::include::v8_object::{Object, ObjectWrappable, ObjectWrapperTypeInfo};
use crate::include::v8_platform::PageAllocator;
use crate::include::v8_sandbox::cpp_heap_pointer_tag;
use crate::include::v8_typed_array::TypedArray;
use crate::lib::array::array;
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_SEQ_CST, __atomic_base, __cxx_atomic_base_impl, atomic};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::src::base::logging::{
    check, check_eq, check_not_null, cmp_eq_impl_i32_lhs, cmp_eq_impl_ptr_mutrtcvoid, v8_fatal,
};
use crate::src::execution::isolate;
use crate::src::objects::backing_store;
#[cfg(feature = "builtins")]
use crate::src::builtins::copies::src::base::logging::cmp_eq_impl;
#[cfg(feature = "cctest")]
use crate::test_::cctest::cctest::{
    CcTest, LocalContext, RegisterThreadedTest, compile_run_checked, compile_run_str, v8_compile_str,
    v8_run_int32value, v8_str,
};
#[cfg(feature = "cctest")]
use crate::test_::cctest::copies::src::base::logging::cmp_lt_impl;
#[cfg(feature = "cctest")]
use crate::test_::cctest::heap::heap_utils::{empty_new_space_using_gc, invoke_major_gc, invoke_minor_gc};
#[cfg(feature = "cctest")]
use crate::test_::cctest::test_api::check_internal_fields_are_zero;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32_2;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_typed_array;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation::{AllocationDispatcher, CanContainMixins, make_garbage_collected};
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::internal::finalizer_trait::DynDestroy;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::{BackingStoreInitializationMode, BackingStoreOnFailureMode};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::{Context, ContextScope, ExtensionConfiguration};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_cppgc::CppHeap;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_exception::TryCatch;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_external_memory_accounter::ExternalMemoryAccounter;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_internal::{HEAP_OBJECT_TAG, ValueHelper};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::CreateParams;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{HandleScope, MaybeLocal};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::Maybe;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_microtask_queue::MicrotaskQueue;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::EMBEDDER_DATA_TYPE_TAG_DEFAULT;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::{Primitive, undefined};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_template::ObjectTemplate;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_value::Value;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{make_shared_2, weak_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::span::span;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorArrayBuffer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::Utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{
    check_eq_3, check_ge_2, check_null, cmp_eq_impl_i32_usize, cmp_eq_impl_ptr_7, cmp_eq_impl_ptr_ptr, cmp_eq_impl_void,
};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::{Use, use_};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strings::sn_print_f;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strong_alias::ImmutableFlag;
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::base::logging::{cmp_eq_impl_isize, cmp_eq_impl_u32};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::{DisableConservativeStackScanningScopeForTesting, Heap};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array_buffer::{JSArrayBuffer, JSTypedArray};
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::sandbox::empty_backing_store_buffer;

// Too large ArrayBuffer.

pub static UNREASONABLE_SIZE: rt::Global<usize> = rt::Global::new(1 << 53);

pub unsafe fn check_data_view_is_detached(dv: Local<DataView>) {
    check_eq!(
        0,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView) as i32,
        c"0 == static_cast<int>(dv->ByteLength())"
    );
    check_eq!(
        0,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView) as i32,
        c"0 == static_cast<int>(dv->ByteOffset())"
    );
}

pub unsafe fn check_is_detached(ta: Local<TypedArray>) {
    check_eq!(
        0,
        ArrayBufferView::byte_length(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView) as i32,
        c"0 == static_cast<int>(ta->ByteLength())"
    );
    check_eq!(
        0,
        TypedArray::length(Local::<TypedArray>::arrow(&raw const ta)) as i32,
        c"0 == static_cast<int>(ta->Length())"
    );
    check_eq!(
        0,
        ArrayBufferView::byte_offset(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView) as i32,
        c"0 == static_cast<int>(ta->ByteOffset())"
    );
}

#[cfg(feature = "cctest")]
pub unsafe fn check_is_typed_array_var_detached(name: *const i8) {
    rt::local!(source, array<i8, 1024>);
    sn_print_f(
        <span<i8>>::from_array_mut::<array<i8, 1024>, 1024>(source),
        c"%s.byteLength == 0 && %s.byteOffset == 0 && %s.length == 0".as_ptr(),
        rt::va!(name, name, name),
    );
    check!(
        Value::is_true(Local::<Value>::arrow(&compile_run_str(array::<i8, 1024>::data_mut(source)))),
        c"CompileRun(source.data())->IsTrue()"
    );
    let ta = compile_run_str(name).as_typed_array();
    check_is_detached(ta);
}

pub trait NewFloat64Array<S>: Sized {
    unsafe fn new(that: Local<S>) -> Self;
}

pub trait New<S>: Sized {
    unsafe fn new(that: Local<S>) -> Self;
}

pub trait Make: Sized {
    unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self>;
}

pub trait Make_2: Sized {
    unsafe fn make(array_buffer: Local<ArrayBufferBase>, byte_offset: usize, length: usize) -> Local<Self>;
}

#[cfg(feature = "cctest")]
pub unsafe fn create_and_check<TypedArray: Copy, const ELEMENT_SIZE: i32>(
    ab: Local<ArrayBuffer>,
    byte_offset: i32,
    length: i32,
) -> Local<TypedArray>
where
    TypedArray: Make,
    Local<ArrayBufferView>: NewFloat64Array<TypedArray>,
{
    let ta = <TypedArray as Make>::make(
        Local::<ArrayBufferBase>::from_local_array_buffer(ab),
        byte_offset as usize,
        length as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(<Local<
        ArrayBufferView,
    > as NewFloat64Array<
        TypedArray,
    >>::new(ta));
    check_eq!(
        byte_offset,
        ArrayBufferView::byte_offset(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView) as i32,
        c"byteOffset == static_cast<int>(ta->ByteOffset())"
    );
    check_eq!(
        length,
        v8_typed_array::TypedArray::length(Local::<TypedArray>::arrow(&raw const ta) as *mut v8_typed_array::TypedArray)
            as i32,
        c"length == static_cast<int>(ta->Length())"
    );
    check_eq!(
        length.wrapping_mul(ELEMENT_SIZE),
        ArrayBufferView::byte_length(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView) as i32,
        c"length * kElementSize == static_cast<int>(ta->ByteLength())"
    );
    ta
}

#[cfg(feature = "cctest")]
pub unsafe fn create_and_check_1<TypedArray: Copy>(
    ab: Local<ArrayBuffer>,
    byte_offset: i32,
    length: i32,
) -> Local<TypedArray>
where
    TypedArray: Make_2,
    Local<ArrayBufferView>: New<TypedArray>,
{
    let ta = <TypedArray as Make_2>::make(
        Local::<ArrayBufferBase>::from_local_array_buffer(ab),
        byte_offset as usize,
        length as usize,
    );
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(<Local<
        ArrayBufferView,
    > as New<TypedArray>>::new(
        ta
    ));
    check_eq!(
        byte_offset,
        ArrayBufferView::byte_offset(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView) as i32,
        c"byteOffset == static_cast<int>(ta->ByteOffset())"
    );
    check_eq!(
        length,
        v8_typed_array::TypedArray::length(Local::<TypedArray>::arrow(&raw const ta) as *mut v8_typed_array::TypedArray)
            as i32,
        c"length == static_cast<int>(ta->Length())"
    );
    check_eq!(
        length,
        ArrayBufferView::byte_length(Local::<TypedArray>::arrow(&raw const ta) as *mut ArrayBufferView) as i32,
        c"length * kElementSize == static_cast<int>(ta->ByteLength())"
    );
    ta
}

pub unsafe fn externalize(ab: Local<ArrayBuffer>) -> shared_ptr<BackingStore> {
    let mut backing_store =
        ArrayBufferBase::get_backing_store(Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase);
    let _backing_store = rt::guard(&raw mut backing_store);
    core::mem::forget(_backing_store);
    backing_store
}

pub unsafe fn externalize_shared_array_buffer(ab: Local<SharedArrayBuffer>) -> shared_ptr<BackingStore> {
    let mut backing_store =
        ArrayBufferBase::get_backing_store(Local::<SharedArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase);
    let _backing_store = rt::guard(&raw mut backing_store);
    core::mem::forget(_backing_store);
    backing_store
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_api_internal_to_external() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check_internal_fields_are_zero::<ArrayBuffer, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    let _cmp = cmp_eq_impl_i32_usize(
        1024,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"1024 == ab->ByteLength()");
    invoke_major_gc(CcTest::heap());
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab));
    let _cmp = cmp_eq_impl_i32_usize(1024, BackingStore::byte_length(backing_store.arrow()));
    rt::check!(_cmp, v8_fatal, c"1024 == backing_store->ByteLength()");
    let data = BackingStore::data(backing_store.arrow()) as *mut u8;
    check_not_null!(data, c"(data) != nullptr");
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"ab".as_ptr())),
            Local::<Value>::from_local_array_buffer(ab)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let mut result = compile_run_str(c"ab.byteLength".as_ptr());
    check_eq!(
        1024,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8 = new Uint8Array(ab);u8[0] = 0xFF;u8[1] = 0xAA;u8.length".as_ptr());
    check_eq!(
        1024,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    let _cmp = cmp_eq_impl_i32_2(0xFF, *data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xFF == data[0]");
    let _cmp = cmp_eq_impl_i32_2(0xAA, *data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xAA == data[1]");
    *data.add(0) = 0xCC;
    *data.add(1) = 0x11;
    result = compile_run_str(c"u8[0] + u8[1]".as_ptr());
    check_eq!(
        0xDD,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_api_internal_to_external() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p(),
        Some(test_array_buffer_api_internal_to_external),
        c"ArrayBuffer_ApiInternalToExternal".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_api_internal_to_external() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p(),
        Some(test_array_buffer_api_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ApiInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_api_maybe_new() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Reasonable-sized ArrayBuffer.
    let mut maybe_ab = ArrayBuffer::maybe_new(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check!(!maybe_ab.is_empty(), c"!maybe_ab.IsEmpty()");
    let ab = Local::<ArrayBuffer>::cast_2(MaybeLocal::<ArrayBuffer>::to_local_checked(&raw mut maybe_ab));
    check_internal_fields_are_zero::<ArrayBuffer, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    let _cmp = cmp_eq_impl_i32_usize(
        1024,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"1024 == ab->ByteLength()");
    invoke_major_gc(CcTest::heap());
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab));
    let _cmp = cmp_eq_impl_i32_usize(1024, BackingStore::byte_length(backing_store.arrow()));
    rt::check!(_cmp, v8_fatal, c"1024 == backing_store->ByteLength()");
    let data = BackingStore::data(backing_store.arrow()) as *mut u8;
    check_not_null!(data, c"(data) != nullptr");
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"ab".as_ptr())),
            Local::<Value>::from_local_array_buffer(ab)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let result = compile_run_str(c"ab.byteLength".as_ptr());
    check_eq!(
        1024,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    let maybe_ab_2 =
        ArrayBuffer::maybe_new(isolate, *UNREASONABLE_SIZE.p(), BackingStoreInitializationMode::ZeroInitialized);
    check!(maybe_ab_2.is_empty(), c"maybe_ab_2.IsEmpty()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_API_MAYBE_NEW: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_api_maybe_new() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_API_MAYBE_NEW.p(),
        Some(test_array_buffer_api_maybe_new),
        c"ArrayBuffer_ApiMaybeNew".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_API_MAYBE_NEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_api_maybe_new() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_API_MAYBE_NEW.p(),
        Some(test_array_buffer_api_maybe_new),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ApiMaybeNew".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_API_MAYBE_NEW.p());
}

/// Limits the max size of each allocation, but doesn't limit the
/// total allocation size.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedAllocator {
    pub base: ArrayBufferAllocator,
    pub limit: usize,
    pub underlying_allocator: *mut ArrayBufferAllocator,
}

impl RestrictedAllocator {
    #[inline]
    pub unsafe fn new(limit: usize) -> Self {
        let mut this = Self {
            base: ArrayBufferAllocator::new(),
            limit,
            underlying_allocator: ArrayBufferAllocator::new_default_allocator(),
        };
        this.base.vptr = rt::table!(RESTRICTED_ALLOCATOR_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).underlying_allocator.is_null() {
            ArrayBufferAllocator::delete((*this).underlying_allocator);
        }
        ArrayBufferAllocator::destroy(this as *mut ArrayBufferAllocator);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        ArrayBufferAllocator::allocate((*this).underlying_allocator, length)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        ArrayBufferAllocator::allocate_uninitialized((*this).underlying_allocator, length)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        ArrayBufferAllocator::free((*this).underlying_allocator, data, length);
    }

    #[inline]
    pub unsafe fn max_allocation_size(this: *const Self) -> usize { (*this).limit }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedAllocatorVtable {
    pub destroy: unsafe fn(*mut RestrictedAllocator),
    pub delete: unsafe fn(*mut RestrictedAllocator),
    pub allocate: unsafe fn(*mut RestrictedAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut RestrictedAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut RestrictedAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const RestrictedAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut RestrictedAllocator) -> *mut PageAllocator,
}

impl rt::Destroy for RestrictedAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut RestrictedAllocator) { RestrictedAllocator::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static RESTRICTED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<RestrictedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RestrictedAllocatorVtable {
            destroy: RestrictedAllocator::destroy,
            delete: |p0| unsafe {
                RestrictedAllocator::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            allocate: RestrictedAllocator::allocate,
            allocate_uninitialized: RestrictedAllocator::allocate_uninitialized,
            free: RestrictedAllocator::free,
            max_allocation_size: RestrictedAllocator::max_allocation_size,
            get_page_allocator: |p0| unsafe {
                ArrayBufferAllocator::get_page_allocator(p0 as *mut ArrayBufferAllocator)
            },
        },
    },));

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_max_size() {
    rt::scoped!(RestrictedAllocator, allocator = RestrictedAllocator::new(32768));
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = &raw mut allocator as *mut ArrayBufferAllocator;
    let isolate = Isolate::make(create_params);
    Isolate::enter(isolate);
    {
        let heap = isolate::Isolate::heap_mut(isolate as *mut isolate::Isolate);
        let gc_count = Heap::gc_count(heap);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context = LocalContext::construct_with_isolate(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        // OK size.
        let maybe_ab = ArrayBuffer::maybe_new(isolate, 32768, BackingStoreInitializationMode::ZeroInitialized);
        check!(!maybe_ab.is_empty(), c"!maybe_ab.IsEmpty()");
        // OK size.
        let maybe_ab2 = ArrayBuffer::maybe_new(isolate, 32768, BackingStoreInitializationMode::ZeroInitialized);
        check!(!maybe_ab2.is_empty(), c"!maybe_ab2.IsEmpty()");
        // Too big.
        let maybe_ab3 = ArrayBuffer::maybe_new(isolate, 32769, BackingStoreInitializationMode::ZeroInitialized);
        check!(maybe_ab3.is_empty(), c"maybe_ab3.IsEmpty()");
        // The large allocations should be rejected without running a GC first.
        let _cmp = cmp_eq_impl(gc_count, Heap::gc_count(heap));
        rt::check!(_cmp, v8_fatal, c"gc_count == heap->gc_count()");
    }
    Isolate::exit(isolate);
    Isolate::dispose(isolate);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_MAX_SIZE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_max_size() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_MAX_SIZE.p(),
        Some(test_array_buffer_max_size),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_MaxSize".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_MAX_SIZE.p());
}

/// Limits the total allocated size of array buffer backings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TotalAllocator {
    pub base: ArrayBufferAllocator,
    pub limit: usize,
    pub remaining: atomic<usize, AtomicBaseTrue<usize>>,
    pub underlying_allocator: *mut ArrayBufferAllocator,
}

impl TotalAllocator {
    #[inline]
    pub unsafe fn new(limit: usize) -> Self {
        let mut this = Self {
            base: ArrayBufferAllocator::new(),
            limit,
            remaining: atomic::<usize, AtomicBaseTrue<usize>>::from_d(limit),
            underlying_allocator: ArrayBufferAllocator::new_default_allocator(),
        };
        this.base.vptr = rt::table!(TOTAL_ALLOCATOR_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        check!(
            __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).remaining.base.base,
                MEMORY_ORDER_SEQ_CST
            ) == (*this).limit,
            c"remaining_.load() == limit_"
        );
        if !(*this).underlying_allocator.is_null() {
            ArrayBufferAllocator::delete((*this).underlying_allocator);
        }
        ArrayBufferAllocator::destroy(this as *mut ArrayBufferAllocator);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length
            > __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).remaining.base.base,
                MEMORY_ORDER_SEQ_CST,
            )
        {
            return std::ptr::null_mut::<rt::c_void>();
        }
        let result = ArrayBufferAllocator::allocate((*this).underlying_allocator, length);
        Self::update(this, 0usize.wrapping_sub(length) as isize);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        if length
            > __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).remaining.base.base,
                MEMORY_ORDER_SEQ_CST,
            )
        {
            return std::ptr::null_mut::<rt::c_void>();
        }
        let result = ArrayBufferAllocator::allocate_uninitialized((*this).underlying_allocator, length);
        Self::update(this, 0usize.wrapping_sub(length) as isize);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        Self::update(this, length as isize);
        ArrayBufferAllocator::free((*this).underlying_allocator, data, length);
    }

    #[inline]
    pub unsafe fn max_allocation_size(this: *const Self) -> usize { (*this).limit }

    #[inline]
    pub unsafe fn update(this: *mut Self, difference: isize) {
        loop {
            let mut previous = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::load(
                &raw const (*this).remaining.base.base,
                MEMORY_ORDER_SEQ_CST,
            );
            let next = previous.wrapping_add(difference as usize);
            let success = __atomic_base::<usize, __cxx_atomic_base_impl<usize>>::compare_exchange_weak(
                &raw mut (*this).remaining.base.base,
                &raw mut previous,
                next,
                MEMORY_ORDER_SEQ_CST,
            );
            if success {
                return;
            }
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TotalAllocatorVtable {
    pub destroy: unsafe fn(*mut TotalAllocator),
    pub delete: unsafe fn(*mut TotalAllocator),
    pub allocate: unsafe fn(*mut TotalAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut TotalAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut TotalAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const TotalAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut TotalAllocator) -> *mut PageAllocator,
}

impl rt::Destroy for TotalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut TotalAllocator) { TotalAllocator::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static TOTAL_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<TotalAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TotalAllocatorVtable {
        destroy: TotalAllocator::destroy,
        delete: |p0| unsafe {
            TotalAllocator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: TotalAllocator::allocate,
        allocate_uninitialized: TotalAllocator::allocate_uninitialized,
        free: TotalAllocator::free,
        max_allocation_size: TotalAllocator::max_allocation_size,
        get_page_allocator: |p0| unsafe { ArrayBufferAllocator::get_page_allocator(p0 as *mut ArrayBufferAllocator) },
    },
},));

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_total_size() {
    rt::scoped!(TotalAllocator, allocator = TotalAllocator::new(32768));
    rt::object!(create_params = CreateParams::construct());
    (*create_params).array_buffer_allocator = &raw mut allocator as *mut ArrayBufferAllocator;
    let mut isolate = Isolate::make(create_params);
    Isolate::enter(isolate);
    {
        let heap = isolate::Isolate::heap_mut(isolate as *mut isolate::Isolate);
        let gc_count = Heap::gc_count(heap);
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context = LocalContext::construct_with_isolate(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                Local::<ObjectTemplate>::new(),
                Local::<Value>::new()
            )
        );
        // When some allocation below fails, we need to invoke GC without stack,
        // otherwise some objects may not be reclaimed because of conservative
        // stack scanning (CSS). Objects that are to be retained from this GC must
        // be placed in the array of globals, as CSS is disabled.
        rt::object!(no_stack_scanning = DisableConservativeStackScanningScopeForTesting::construct(heap));
        rt::scoped!(VectorArrayBuffer, globals = VectorArrayBuffer::new());
        // Too big.
        let maybe_ab1 = ArrayBuffer::maybe_new(isolate, 32769, BackingStoreInitializationMode::ZeroInitialized);
        check!(maybe_ab1.is_empty(), c"maybe_ab1.IsEmpty()");
        // Too big shared.
        let maybe_sab = SharedArrayBuffer::maybe_new(isolate, 32769, BackingStoreInitializationMode::ZeroInitialized);
        check!(maybe_sab.is_empty(), c"maybe_sab.IsEmpty()");
        // Too big backing store.
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(isolate, 32769, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::ReturnNull));
        check!(!backing_store.to_bool(), c"!backing_store");
        // Too big shared backing store.
        rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, shared_backing_store = SharedArrayBuffer::new_backing_store(isolate, 32769, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::ReturnNull));
        check!(!shared_backing_store.to_bool(), c"!shared_backing_store");
        // Take half size.
        let mut maybe_ab2 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
        check!(!maybe_ab2.is_empty(), c"!maybe_ab2.IsEmpty()");
        VectorArrayBuffer::emplace_back_7::<*mut Isolate, Local<ArrayBuffer>, *mut Isolate, Local<ArrayBuffer>>(
            &raw mut globals,
            &raw mut isolate,
            &mut MaybeLocal::<ArrayBuffer>::to_local_checked(&raw mut maybe_ab2),
        );
        // The large allocations should be rejected without running a GC first.
        let _cmp = cmp_eq_impl(gc_count, Heap::gc_count(heap));
        rt::check!(_cmp, v8_fatal, c"gc_count == heap->gc_count()");
        {
            let _inner_scope = rt::scoped(HandleScope::new(isolate));
            // Take second half size.
            let maybe_ab3 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
            check!(!maybe_ab3.is_empty(), c"!maybe_ab3.IsEmpty()");
            // Fails because of total size
            let maybe_ab4 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
            check!(maybe_ab4.is_empty(), c"maybe_ab4.IsEmpty()");
        }
        // We exit the inner scope and the last array buffer can be GCed.
        // Take second half size again.
        let mut maybe_ab5 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
        check!(!maybe_ab5.is_empty(), c"!maybe_ab5.IsEmpty()");
        VectorArrayBuffer::emplace_back_7::<*mut Isolate, Local<ArrayBuffer>, *mut Isolate, Local<ArrayBuffer>>(
            &raw mut globals,
            &raw mut isolate,
            &mut MaybeLocal::<ArrayBuffer>::to_local_checked(&raw mut maybe_ab5),
        );
        // The last allocation can't be done without a GC.
        let _cmp = cmp_lt_impl(gc_count, Heap::gc_count(heap));
        rt::check!(_cmp, v8_fatal, c"gc_count < heap->gc_count()");
        // Fails because of total size
        let maybe_ab6 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
        check!(maybe_ab6.is_empty(), c"maybe_ab6.IsEmpty()");
    }
    Isolate::exit(isolate);
    Isolate::dispose(isolate);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_TOTAL_SIZE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_total_size() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_TOTAL_SIZE.p(),
        Some(test_array_buffer_total_size),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_TotalSize".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_TOTAL_SIZE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_js_internal_to_external() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut result = compile_run_str(
        c"var ab1 = new ArrayBuffer(2);var u8_a = new Uint8Array(ab1);u8_a[0] = 0xAA;u8_a[1] = 0xFF; u8_a.buffer"
            .as_ptr(),
    );
    let ab1 = result.as_array_buffer();
    check_internal_fields_are_zero::<ArrayBuffer, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab1);
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"2 == ab1->ByteLength()");
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab1));
    result = compile_run_str(c"ab1.byteLength".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"2 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[0]".as_ptr());
    check_eq!(
        0xAA,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xAA == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[1]".as_ptr());
    check_eq!(
        0xFF,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8_b = new Uint8Array(ab1);u8_b[0] = 0xBB;u8_a[0]".as_ptr());
    check_eq!(
        0xBB,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xBB == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_b[1]".as_ptr());
    check_eq!(
        0xFF,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    let _cmp = cmp_eq_impl_i32_usize(2, BackingStore::byte_length(backing_store.arrow()));
    rt::check!(_cmp, v8_fatal, c"2 == backing_store->ByteLength()");
    let ab1_data = BackingStore::data(backing_store.arrow()) as *mut u8;
    let _cmp = cmp_eq_impl_i32_2(0xBB, *ab1_data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xBB == ab1_data[0]");
    let _cmp = cmp_eq_impl_i32_2(0xFF, *ab1_data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xFF == ab1_data[1]");
    *ab1_data.add(0) = 0xCC;
    *ab1_data.add(1) = 0x11;
    result = compile_run_str(c"u8_a[0] + u8_a[1]".as_ptr());
    check_eq!(
        0xDD,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_js_internal_to_external() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p(),
        Some(test_array_buffer_js_internal_to_external),
        c"ArrayBuffer_JSInternalToExternal".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_js_internal_to_external() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p(),
        Some(test_array_buffer_js_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_JSInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_disable_detach() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
    check!(
        ArrayBufferBase::is_detachable(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        c"ab->IsDetachable()"
    );
    let buf = Utils::open_direct_handle_array_buffer(Local::<ArrayBuffer>::deref(&raw const ab));
    JSArrayBuffer::set_is_detachable(buf.arrow().arrow().arrow(), false);
    check!(
        !ArrayBufferBase::is_detachable(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        c"!ab->IsDetachable()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DISABLE_DETACH: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_disable_detach() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_DISABLE_DETACH.p(),
        Some(test_array_buffer_disable_detach),
        c"ArrayBuffer_DisableDetach".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DISABLE_DETACH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_disable_detach() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_DISABLE_DETACH.p(),
        Some(test_array_buffer_disable_detach),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DisableDetach".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DISABLE_DETACH.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detaching_api() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let buffer = ArrayBuffer::make_usize(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    let u8a = create_and_check_1::<Uint8Array>(buffer, 1, 1023);
    let u8c = create_and_check_1::<Uint8ClampedArray>(buffer, 1, 1023);
    let i8a = create_and_check_1::<Int8Array>(buffer, 1, 1023);
    let u16a = create_and_check::<Uint16Array, 2>(buffer, 2, 511);
    let i16a = create_and_check::<Int16Array, 2>(buffer, 2, 511);
    let u32a = create_and_check::<Uint32Array, 4>(buffer, 4, 255);
    let i32a = create_and_check::<Int32Array, 4>(buffer, 4, 255);
    let f32a = create_and_check::<Float32Array, 4>(buffer, 4, 255);
    let f64a = create_and_check::<Float64Array, 8>(buffer, 8, 127);
    let dv = DataView::make(Local::<ArrayBufferBase>::from_local_array_buffer(buffer), 1, 1023);
    check_internal_fields_are_zero::<ArrayBufferView, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(Local::<
        ArrayBufferView,
    >::from_local_data_view(
        dv
    ));
    let _cmp = cmp_eq_impl_i32_usize(
        1,
        ArrayBufferView::byte_offset(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1 == dv->ByteOffset()");
    let _cmp = cmp_eq_impl_i32_usize(
        1023,
        ArrayBufferView::byte_length(Local::<DataView>::arrow(&raw const dv) as *mut ArrayBufferView),
    );
    rt::check!(_cmp, v8_fatal, c"1023 == dv->ByteLength()");
    &mut rt::scoped(externalize(buffer)).0 as *mut shared_ptr<BackingStore>;
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const buffer), Local::<Value>::new()).check();
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const buffer) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"0 == buffer->ByteLength()");
    check_is_detached(Local::<TypedArray>::from_local_uint8_array(u8a));
    check_is_detached(Local::<TypedArray>::from_local_uint8_clamped_array(u8c));
    check_is_detached(Local::<TypedArray>::from_local_int8_array(i8a));
    check_is_detached(Local::<TypedArray>::from_local_uint16_array(u16a));
    check_is_detached(Local::<TypedArray>::from_local_int16_array(i16a));
    check_is_detached(Local::<TypedArray>::from_local_uint32_array(u32a));
    check_is_detached(Local::<TypedArray>::from_local_int32_array(i32a));
    check_is_detached(Local::<TypedArray>::from_local_float32_array(f32a));
    check_is_detached(Local::<TypedArray>::from_local_float64_array(f64a));
    check_data_view_is_detached(dv);
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DETACHING_API: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_detaching_api() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_DETACHING_API.p(),
        Some(test_array_buffer_detaching_api),
        c"ArrayBuffer_DetachingApi".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACHING_API: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detaching_api() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_DETACHING_API.p(),
        Some(test_array_buffer_detaching_api),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachingApi".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACHING_API.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detaching_script() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"var ab = new ArrayBuffer(1024);var u8a = new Uint8Array(ab, 1, 1023);var u8c = new Uint8ClampedArray(ab, 1, 1023);var i8a = new Int8Array(ab, 1, 1023);var u16a = new Uint16Array(ab, 2, 511);var i16a = new Int16Array(ab, 2, 511);var u32a = new Uint32Array(ab, 4, 255);var i32a = new Int32Array(ab, 4, 255);var f32a = new Float32Array(ab, 4, 255);var f64a = new Float64Array(ab, 8, 127);var dv = new DataView(ab, 1, 1023);".as_ptr());
    let ab = compile_run_str(c"ab".as_ptr()).as_array_buffer();
    let dv = compile_run_str(c"dv".as_ptr()).as_data_view();
    &mut rt::scoped(externalize(ab)).0 as *mut shared_ptr<BackingStore>;
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const ab), Local::<Value>::new()).check();
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab->ByteLength()");
    check_eq!(
        0,
        v8_run_int32value(v8_compile_str(c"ab.byteLength".as_ptr())),
        c"0 == v8_run_int32value(v8_compile(\"ab.byteLength\"))"
    );
    check_is_typed_array_var_detached(c"u8a".as_ptr());
    check_is_typed_array_var_detached(c"u8c".as_ptr());
    check_is_typed_array_var_detached(c"i8a".as_ptr());
    check_is_typed_array_var_detached(c"u16a".as_ptr());
    check_is_typed_array_var_detached(c"i16a".as_ptr());
    check_is_typed_array_var_detached(c"u32a".as_ptr());
    check_is_typed_array_var_detached(c"i32a".as_ptr());
    check_is_typed_array_var_detached(c"f32a".as_ptr());
    check_is_typed_array_var_detached(c"f64a".as_ptr());
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"dv.byteLength == 0 ".as_ptr());
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"dv.byteOffset == 0".as_ptr());
        check!(TryCatch::has_caught(try_catch), c"try_catch.HasCaught()");
    }
    check_data_view_is_detached(dv);
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DETACHING_SCRIPT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_detaching_script() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_DETACHING_SCRIPT.p(),
        Some(test_array_buffer_detaching_script),
        c"ArrayBuffer_DetachingScript".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACHING_SCRIPT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detaching_script() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_DETACHING_SCRIPT.p(),
        Some(test_array_buffer_detaching_script),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachingScript".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACHING_SCRIPT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_was_detached() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 0, BackingStoreInitializationMode::ZeroInitialized);
    check!(
        !ArrayBufferBase::was_detached(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        c"!ab->WasDetached()"
    );
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const ab), Local::<Value>::new()).check();
    check!(
        ArrayBufferBase::was_detached(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        c"ab->WasDetached()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_WAS_DETACHED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_was_detached() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_WAS_DETACHED.p(),
        Some(test_array_buffer_was_detached),
        c"ArrayBuffer_WasDetached".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_WAS_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_was_detached() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_WAS_DETACHED.p(),
        Some(test_array_buffer_was_detached),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_WasDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_WAS_DETACHED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_non_detachable_was_detached() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"\n    var wasmMemory = new WebAssembly.Memory({initial: 1, maximum: 2});\n  ".as_ptr());
    let non_detachable = compile_run_str(c"wasmMemory.buffer".as_ptr()).as_array_buffer();
    check!(
        !ArrayBufferBase::is_detachable(
            Local::<ArrayBuffer>::arrow(&raw const non_detachable) as *const ArrayBufferBase
        ),
        c"!non_detachable->IsDetachable()"
    );
    check!(
        !ArrayBufferBase::was_detached(Local::<ArrayBuffer>::arrow(&raw const non_detachable) as *const ArrayBufferBase),
        c"!non_detachable->WasDetached()"
    );
    compile_run_str(c"wasmMemory.grow(1)".as_ptr());
    check!(
        !ArrayBufferBase::is_detachable(
            Local::<ArrayBuffer>::arrow(&raw const non_detachable) as *const ArrayBufferBase
        ),
        c"!non_detachable->IsDetachable()"
    );
    check!(
        ArrayBufferBase::was_detached(Local::<ArrayBuffer>::arrow(&raw const non_detachable) as *const ArrayBufferBase),
        c"non_detachable->WasDetached()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_non_detachable_was_detached() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED.p(),
        Some(test_array_buffer_non_detachable_was_detached),
        c"ArrayBuffer_NonDetachableWasDetached".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_non_detachable_was_detached() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED.p(),
        Some(test_array_buffer_non_detachable_was_detached),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NonDetachableWasDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_externalize_empty() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 2, BackingStoreInitializationMode::ZeroInitialized);
    check_internal_fields_are_zero::<ArrayBuffer, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"2 == ab->ByteLength()");
    // Externalize the buffer (taking ownership of the backing store memory).
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab));
    let u8a = Uint8Array::make(Local::<ArrayBufferBase>::from_local_array_buffer(ab), 0, 0);
    // Calling get_buffer() will materialize the ArrayBuffer (transitioning it from
    // on-heap to off-heap if need be). This should not affect whether it is
    // marked as is_external or not.
    use_!(Use::new::<Local<ArrayBufferBase>>(&mut ArrayBufferView::get_buffer(
        Local::<Uint8Array>::arrow(&raw const u8a) as *mut ArrayBufferView
    )));
    let _cmp = cmp_eq_impl_i32_usize(2, BackingStore::byte_length(backing_store.arrow()));
    rt::check!(_cmp, v8_fatal, c"2 == backing_store->ByteLength()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_EXTERNALIZE_EMPTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_externalize_empty() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_EXTERNALIZE_EMPTY.p(),
        Some(test_array_buffer_externalize_empty),
        c"ArrayBuffer_ExternalizeEmpty".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_EXTERNALIZE_EMPTY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_externalize_empty() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_EXTERNALIZE_EMPTY.p(),
        Some(test_array_buffer_externalize_empty),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ExternalizeEmpty".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_EXTERNALIZE_EMPTY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_api_internal_to_external() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::make_usize(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check_internal_fields_are_zero::<SharedArrayBuffer, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    let _cmp = cmp_eq_impl_i32_usize(
        1024,
        ArrayBufferBase::byte_length(Local::<SharedArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"1024 == ab->ByteLength()");
    invoke_major_gc(CcTest::heap());
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize_shared_array_buffer(ab));
    let _cmp = cmp_eq_impl_i32_usize(1024, BackingStore::byte_length(backing_store.arrow()));
    rt::check!(_cmp, v8_fatal, c"1024 == backing_store->ByteLength()");
    let data = BackingStore::data(backing_store.arrow()) as *mut u8;
    check_not_null!(data, c"(data) != nullptr");
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"ab".as_ptr())),
            Local::<Value>::from_local_shared_array_buffer(ab)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let mut result = compile_run_str(c"ab.byteLength".as_ptr());
    check_eq!(
        1024,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8 = new Uint8Array(ab);u8[0] = 0xFF;u8[1] = 0xAA;u8.length".as_ptr());
    check_eq!(
        1024,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    let _cmp = cmp_eq_impl_i32_2(0xFF, *data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xFF == data[0]");
    let _cmp = cmp_eq_impl_i32_2(0xAA, *data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xAA == data[1]");
    *data.add(0) = 0xCC;
    *data.add(1) = 0x11;
    result = compile_run_str(c"u8[0] + u8[1]".as_ptr());
    check_eq!(
        0xDD,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_api_internal_to_external() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p(),
        Some(test_shared_array_buffer_api_internal_to_external),
        c"SharedArrayBuffer_ApiInternalToExternal".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_api_internal_to_external() {
    CcTest::construct(
        REGISTER_TEST_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p(),
        Some(test_shared_array_buffer_api_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_ApiInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_js_internal_to_external() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut result = compile_run_str(
        c"var ab1 = new SharedArrayBuffer(2);var u8_a = new Uint8Array(ab1);u8_a[0] = 0xAA;u8_a[1] = 0xFF; u8_a.buffer"
            .as_ptr(),
    );
    let ab1 = result.as_shared_array_buffer();
    check_internal_fields_are_zero::<SharedArrayBuffer, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab1);
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferBase::byte_length(Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"2 == ab1->ByteLength()");
    check!(
        !Value::is_external(Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const Value),
        c"!ab1->IsExternal()"
    );
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize_shared_array_buffer(ab1));
    result = compile_run_str(c"ab1.byteLength".as_ptr());
    check_eq!(
        2,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"2 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[0]".as_ptr());
    check_eq!(
        0xAA,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xAA == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[1]".as_ptr());
    check_eq!(
        0xFF,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8_b = new Uint8Array(ab1);u8_b[0] = 0xBB;u8_a[0]".as_ptr());
    check_eq!(
        0xBB,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xBB == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_b[1]".as_ptr());
    check_eq!(
        0xFF,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    let _cmp = cmp_eq_impl_i32_usize(2, BackingStore::byte_length(backing_store.arrow()));
    rt::check!(_cmp, v8_fatal, c"2 == backing_store->ByteLength()");
    let ab1_data = BackingStore::data(backing_store.arrow()) as *mut u8;
    let _cmp = cmp_eq_impl_i32_2(0xBB, *ab1_data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xBB == ab1_data[0]");
    let _cmp = cmp_eq_impl_i32_2(0xFF, *ab1_data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xFF == ab1_data[1]");
    *ab1_data.add(0) = 0xCC;
    *ab1_data.add(1) = 0x11;
    result = compile_run_str(c"u8_a[0] + u8_a[1]".as_ptr());
    check_eq!(
        0xDD,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_js_internal_to_external() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p(),
        Some(test_shared_array_buffer_js_internal_to_external),
        c"SharedArrayBuffer_JSInternalToExternal".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_js_internal_to_external() {
    CcTest::construct(
        REGISTER_TEST_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p(),
        Some(test_shared_array_buffer_js_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_JSInternalToExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_skip_array_buffer_backing_store_during_gc() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let buffer = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), 100);
    // Make sure the pointer looks like a heap object
    let address = buffer as usize | HEAP_OBJECT_TAG as usize;
    let store_ptr = address as *mut rt::c_void;
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(store_ptr, 8, Some(|_: *mut rt::c_void, _: usize, _: *mut rt::c_void| {}), std::ptr::null_mut::<rt::c_void>()));
    // Create ArrayBuffer with pointer-that-cannot-be-visited in the backing store
    let ab = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store));
    // Should not crash
    empty_new_space_using_gc(CcTest::heap());
    invoke_major_gc(CcTest::heap());
    invoke_major_gc(CcTest::heap());
    // Should not move the pointer
    let _cmp = cmp_eq_impl_void(
        BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .arrow(),
        ),
        store_ptr,
    );
    rt::check!(_cmp, v8_fatal, c"ab->GetBackingStore()->Data() == store_ptr");
    let _cmp = cmp_eq_impl_void(
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        store_ptr,
    );
    rt::check!(_cmp, v8_fatal, c"ab->Data() == store_ptr");
    ArrayBufferAllocator::free(CcTest::array_buffer_allocator(), buffer, 100);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_skip_array_buffer_backing_store_during_gc() {
    RegisterThreadedTest::construct(
        REGISTER_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC.p(),
        Some(test_skip_array_buffer_backing_store_during_gc),
        c"SkipArrayBufferBackingStoreDuringGC".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_skip_array_buffer_backing_store_during_gc() {
    CcTest::construct(
        REGISTER_TEST_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC.p(),
        Some(test_skip_array_buffer_backing_store_during_gc),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SkipArrayBufferBackingStoreDuringGC".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_skip_array_buffer_during_scavenge() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Make sure the pointer looks like a heap object
    let tmp = Object::make(isolate);
    let store_ptr = ValueHelper::value_as_address::<Object>(Local::<Object>::deref(&raw const tmp)) as *mut u8;
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(store_ptr as *mut rt::c_void, 8, Some(|_: *mut rt::c_void, _: usize, _: *mut rt::c_void| {}), std::ptr::null_mut::<rt::c_void>()));
    invoke_minor_gc(CcTest::heap());
    // Create ArrayBuffer with pointer-that-cannot-be-visited in the backing store
    let ab = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store));
    // Should not crash,
    // i.e. backing store pointer should not be treated as a heap object pointer
    empty_new_space_using_gc(CcTest::heap());
    let _cmp = cmp_eq_impl_ptr_7::<rt::c_void, u8>(
        BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .arrow(),
        ),
        store_ptr,
    );
    rt::check!(_cmp, v8_fatal, c"ab->GetBackingStore()->Data() == store_ptr");
    let _cmp = cmp_eq_impl_ptr_7::<rt::c_void, u8>(
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        store_ptr,
    );
    rt::check!(_cmp, v8_fatal, c"ab->Data() == store_ptr");
}

#[cfg(feature = "cctest")]
pub static REGISTER_SKIP_ARRAY_BUFFER_DURING_SCAVENGE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_skip_array_buffer_during_scavenge() {
    RegisterThreadedTest::construct(
        REGISTER_SKIP_ARRAY_BUFFER_DURING_SCAVENGE.p(),
        Some(test_skip_array_buffer_during_scavenge),
        c"SkipArrayBufferDuringScavenge".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SKIP_ARRAY_BUFFER_DURING_SCAVENGE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_skip_array_buffer_during_scavenge() {
    CcTest::construct(
        REGISTER_TEST_SKIP_ARRAY_BUFFER_DURING_SCAVENGE.p(),
        Some(test_skip_array_buffer_during_scavenge),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SkipArrayBufferDuringScavenge".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SKIP_ARRAY_BUFFER_DURING_SCAVENGE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_regress1006600() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = compile_run_checked(isolate, c"new ArrayBuffer()".as_ptr());
    for i in 0..ArrayBufferBase::EMBEDDER_FIELD_COUNT {
        check_null!(Object::get_aligned_pointer_from_internal_field(Local::<Object>::arrow(&ab.as_()), i, EMBEDDER_DATA_TYPE_TAG_DEFAULT), c"(ab.As<v8::Object>()->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)) == nullptr");
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_REGRESS1006600: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_regress1006600() {
    RegisterThreadedTest::construct(REGISTER_REGRESS1006600.p(), Some(test_regress1006600), c"Regress1006600".as_ptr());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_REGRESS1006600: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_regress1006600() {
    CcTest::construct(
        REGISTER_TEST_REGRESS1006600.p(),
        Some(test_regress1006600),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"Regress1006600".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS1006600.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        shared_ptr<BackingStore>,
        backing_store = <shared_ptr<BackingStore>>::from_unique_ptr(
            &mut rt::scoped(ArrayBuffer::new_backing_store(
                isolate,
                100,
                BackingStoreInitializationMode::ZeroInitialized,
                BackingStoreOnFailureMode::OutOfMemory
            ))
            .0
        )
    );
    check!(!BackingStore::is_shared(backing_store.arrow()), c"!backing_store->IsShared()");
    check!(
        !BackingStore::is_resizable_by_user_java_script(backing_store.arrow()),
        c"!backing_store->IsResizableByUserJavaScript()"
    );
    let ab = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::new_copy(backing_store));
    let _cmp = cmp_eq_impl_ptr_ptr::<BackingStore>(
        backing_store.get(),
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .get(),
    );
    rt::check!(_cmp, v8_fatal, c"backing_store.get() == ab->GetBackingStore().get()");
    let _cmp = cmp_eq_impl_void(
        BackingStore::data(backing_store.arrow()),
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"backing_store->Data() == ab->Data()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_backing_store() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE.p(),
        Some(test_array_buffer_new_backing_store),
        c"ArrayBuffer_NewBackingStore".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE.p(),
        Some(test_array_buffer_new_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_resizable_backing_store() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        shared_ptr<BackingStore>,
        backing_store = <shared_ptr<BackingStore>>::from_unique_ptr(
            &mut rt::scoped(ArrayBuffer::new_resizable_backing_store(32, 1024)).0
        )
    );
    check!(!BackingStore::is_shared(backing_store.arrow()), c"!backing_store->IsShared()");
    check!(
        BackingStore::is_resizable_by_user_java_script(backing_store.arrow()),
        c"backing_store->IsResizableByUserJavaScript()"
    );
    let _cmp = cmp_eq_impl_i32_usize(1024, BackingStore::max_byte_length(backing_store.arrow()));
    rt::check!(_cmp, v8_fatal, c"1024 == backing_store->MaxByteLength()");
    let ab = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::new_copy(backing_store));
    let _cmp = cmp_eq_impl_ptr_ptr::<BackingStore>(
        backing_store.get(),
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .get(),
    );
    rt::check!(_cmp, v8_fatal, c"backing_store.get() == ab->GetBackingStore().get()");
    let _cmp = cmp_eq_impl_void(
        BackingStore::data(backing_store.arrow()),
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"backing_store->Data() == ab->Data()");
    check_eq_3!(
        BackingStore::max_byte_length(backing_store.arrow()),
        ArrayBufferBase::max_byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        c"backing_store->MaxByteLength() == ab->MaxByteLength()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_resizable_backing_store() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE.p(),
        Some(test_array_buffer_new_resizable_backing_store),
        c"ArrayBuffer_NewResizableBackingStore".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_resizable_backing_store() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE.p(),
        Some(test_array_buffer_new_resizable_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewResizableBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        shared_ptr<BackingStore>,
        backing_store = <shared_ptr<BackingStore>>::from_unique_ptr(
            &mut rt::scoped(SharedArrayBuffer::new_backing_store(
                isolate,
                100,
                BackingStoreInitializationMode::ZeroInitialized,
                BackingStoreOnFailureMode::OutOfMemory
            ))
            .0
        )
    );
    check!(BackingStore::is_shared(backing_store.arrow()), c"backing_store->IsShared()");
    check!(
        !BackingStore::is_resizable_by_user_java_script(backing_store.arrow()),
        c"!backing_store->IsResizableByUserJavaScript()"
    );
    let ab = SharedArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::new_copy(backing_store));
    let _cmp = cmp_eq_impl_ptr_ptr::<BackingStore>(
        backing_store.get(),
        rt::scoped(ArrayBufferBase::get_backing_store(
            Local::<SharedArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
        ))
        .0
        .get(),
    );
    rt::check!(_cmp, v8_fatal, c"backing_store.get() == ab->GetBackingStore().get()");
    let _cmp = cmp_eq_impl_void(
        BackingStore::data(backing_store.arrow()),
        ArrayBufferBase::data(Local::<SharedArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"backing_store->Data() == ab->Data()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_new_backing_store() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE.p(),
        Some(test_shared_array_buffer_new_backing_store),
        c"SharedArrayBuffer_NewBackingStore".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store() {
    CcTest::construct(
        REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE.p(),
        Some(test_shared_array_buffer_new_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store_unreasonable() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = SharedArrayBuffer::new_backing_store(isolate, *UNREASONABLE_SIZE.p(), BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::ReturnNull));
    check!(!backing_store.to_bool(), c"!backing_store");
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_new_backing_store_unreasonable() {
    RegisterThreadedTest::construct(
        REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p(),
        Some(test_shared_array_buffer_new_backing_store_unreasonable),
        c"SharedArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store_unreasonable() {
    CcTest::construct(
        REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p(),
        Some(test_shared_array_buffer_new_backing_store_unreasonable),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store_unreasonable() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(isolate, *UNREASONABLE_SIZE.p(), BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::ReturnNull));
    check!(!backing_store.to_bool(), c"!backing_store");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_backing_store_unreasonable() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p(),
        Some(test_array_buffer_new_backing_store_unreasonable),
        c"ArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_unreasonable() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p(),
        Some(test_array_buffer_new_backing_store_unreasonable),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_Unreasonable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p());
}

pub static BACKING_STORE_CUSTOM_DATA: rt::Global<*mut rt::c_void> = rt::Global::new(std::ptr::null_mut::<rt::c_void>());

pub static BACKING_STORE_CUSTOM_LENGTH: rt::Global<usize> = rt::Global::new(0);

pub static BACKING_STORE_CUSTOM_CALLED: rt::Global<bool> = rt::Global::new(false);

pub const BACKING_STORE_CUSTOM_DELETER_DATA: isize = 1234567;

#[cfg(feature = "cctest")]
pub unsafe fn backing_store_custom_deleter(data: *mut rt::c_void, length: usize, deleter_data: *mut rt::c_void) {
    check!(!*BACKING_STORE_CUSTOM_CALLED.p(), c"!backing_store_custom_called");
    let _cmp = cmp_eq_impl_void(*BACKING_STORE_CUSTOM_DATA.p(), data);
    rt::check!(_cmp, v8_fatal, c"backing_store_custom_data == data");
    check_eq_3!(*BACKING_STORE_CUSTOM_LENGTH.p(), length, c"backing_store_custom_length == length");
    let _cmp = cmp_eq_impl_isize(BACKING_STORE_CUSTOM_DELETER_DATA, deleter_data as usize as isize);
    rt::check!(_cmp, v8_fatal, c"backing_store_custom_deleter_data == reinterpret_cast<intptr_t>(deleter_data)");
    ArrayBufferAllocator::free(CcTest::array_buffer_allocator(), data, length);
    *BACKING_STORE_CUSTOM_CALLED.p() = true;
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store_custom_deleter() {
    // Create and destroy a backing store.
    *BACKING_STORE_CUSTOM_CALLED.p() = false;
    *BACKING_STORE_CUSTOM_DATA.p() = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), 100);
    *BACKING_STORE_CUSTOM_LENGTH.p() = 100;
    &mut rt::scoped(ArrayBuffer::new_backing_store_void(
        *BACKING_STORE_CUSTOM_DATA.p(),
        *BACKING_STORE_CUSTOM_LENGTH.p(),
        Some(backing_store_custom_deleter),
        BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void,
    ))
    .0 as *mut unique_ptr<BackingStore, default_delete<BackingStore>>;
    check!(*BACKING_STORE_CUSTOM_CALLED.p(), c"backing_store_custom_called");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_custom_deleter() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p(),
        Some(test_array_buffer_new_backing_store_custom_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_CustomDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store_custom_deleter() {
    // Create and destroy a backing store.
    *BACKING_STORE_CUSTOM_CALLED.p() = false;
    *BACKING_STORE_CUSTOM_DATA.p() = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), 100);
    *BACKING_STORE_CUSTOM_LENGTH.p() = 100;
    &mut rt::scoped(SharedArrayBuffer::new_backing_store_void(
        *BACKING_STORE_CUSTOM_DATA.p(),
        *BACKING_STORE_CUSTOM_LENGTH.p(),
        Some(backing_store_custom_deleter),
        BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void,
    ))
    .0 as *mut unique_ptr<BackingStore, default_delete<BackingStore>>;
    check!(*BACKING_STORE_CUSTOM_CALLED.p(), c"backing_store_custom_called");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store_custom_deleter() {
    CcTest::construct(
        REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p(),
        Some(test_shared_array_buffer_new_backing_store_custom_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore_CustomDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store_empty_deleter() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let size: usize = 100;
    let buffer = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), size);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(buffer, size, Some(BackingStore::empty_deleter), std::ptr::null_mut::<rt::c_void>()));
    let external_memory_before =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store));
    let external_memory_after =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    // The ArrayBuffer constructor does not increase the external memory counter.
    // The counter may decrease however if the allocation triggers GC.
    check_ge_2!(external_memory_before, external_memory_after, c"external_memory_before >= external_memory_after");
    ArrayBufferAllocator::free(CcTest::array_buffer_allocator(), buffer, size);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_empty_deleter() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p(),
        Some(test_array_buffer_new_backing_store_empty_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_EmptyDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store_empty_deleter() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let size: usize = 100;
    let buffer = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), size);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = SharedArrayBuffer::new_backing_store_void(buffer, size, Some(BackingStore::empty_deleter), std::ptr::null_mut::<rt::c_void>()));
    let external_memory_before =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    SharedArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store));
    let external_memory_after =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    // The SharedArrayBuffer constructor does not increase the external memory
    // counter. The counter may decrease however if the allocation triggers GC.
    check_ge_2!(external_memory_before, external_memory_after, c"external_memory_before >= external_memory_after");
    ArrayBufferAllocator::free(CcTest::array_buffer_allocator(), buffer, size);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store_empty_deleter() {
    CcTest::construct(
        REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p(),
        Some(test_shared_array_buffer_new_backing_store_empty_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_NewBackingStore_EmptyDeleter".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_not_shared() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
    check!(
        !BackingStore::is_shared(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"!ab->GetBackingStore()->IsShared()"
    );
    check!(
        !BackingStore::is_shared(
            rt::scoped(ArrayBuffer::new_backing_store(
                isolate,
                8,
                BackingStoreInitializationMode::ZeroInitialized,
                BackingStoreOnFailureMode::OutOfMemory
            ))
            .0
            .arrow()
        ),
        c"!v8::ArrayBuffer::NewBackingStore(isolate, 8)->IsShared()"
    );
    *BACKING_STORE_CUSTOM_CALLED.p() = false;
    *BACKING_STORE_CUSTOM_DATA.p() = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), 100);
    *BACKING_STORE_CUSTOM_LENGTH.p() = 100;
    check!(!BackingStore::is_shared(rt::scoped(ArrayBuffer::new_backing_store_void(*BACKING_STORE_CUSTOM_DATA.p(), *BACKING_STORE_CUSTOM_LENGTH.p(), Some(backing_store_custom_deleter), BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void)).0.arrow()), c"!v8::ArrayBuffer::NewBackingStore( backing_store_custom_data, backing_store_custom_length, BackingStoreCustomDeleter, reinterpret_cast<void*>(backing_store_custom_deleter_data)) ->IsShared()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_BACKING_STORE_NOT_SHARED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_backing_store_not_shared() {
    RegisterThreadedTest::construct(
        REGISTER_BACKING_STORE_NOT_SHARED.p(),
        Some(test_backing_store_not_shared),
        c"BackingStore_NotShared".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_NOT_SHARED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_not_shared() {
    CcTest::construct(
        REGISTER_TEST_BACKING_STORE_NOT_SHARED.p(),
        Some(test_backing_store_not_shared),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_NotShared".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_NOT_SHARED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_shared() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
    check!(
        BackingStore::is_shared(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<SharedArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"ab->GetBackingStore()->IsShared()"
    );
    check!(
        BackingStore::is_shared(
            rt::scoped(SharedArrayBuffer::new_backing_store(
                isolate,
                8,
                BackingStoreInitializationMode::ZeroInitialized,
                BackingStoreOnFailureMode::OutOfMemory
            ))
            .0
            .arrow()
        ),
        c"v8::SharedArrayBuffer::NewBackingStore(isolate, 8)->IsShared()"
    );
    *BACKING_STORE_CUSTOM_CALLED.p() = false;
    *BACKING_STORE_CUSTOM_DATA.p() = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), 100);
    *BACKING_STORE_CUSTOM_LENGTH.p() = 100;
    check!(BackingStore::is_shared(rt::scoped(SharedArrayBuffer::new_backing_store_void(*BACKING_STORE_CUSTOM_DATA.p(), *BACKING_STORE_CUSTOM_LENGTH.p(), Some(backing_store_custom_deleter), BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void)).0.arrow()), c"v8::SharedArrayBuffer::NewBackingStore( backing_store_custom_data, backing_store_custom_length, BackingStoreCustomDeleter, reinterpret_cast<void*>(backing_store_custom_deleter_data)) ->IsShared()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_BACKING_STORE_SHARED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_backing_store_shared() {
    RegisterThreadedTest::construct(
        REGISTER_BACKING_STORE_SHARED.p(),
        Some(test_backing_store_shared),
        c"BackingStore_Shared".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_SHARED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_shared() {
    CcTest::construct(
        REGISTER_TEST_BACKING_STORE_SHARED.p(),
        Some(test_backing_store_shared),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_Shared".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_SHARED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store_null_data() {
    // This test creates a BackingStore with nullptr as data. The test then
    // creates an ArrayBuffer and a TypedArray from this BackingStore. Writing
    // into that TypedArray at index 0 is expected to be a no-op, reading from
    // that TypedArray at index 0 should result in the default value '0'.
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(std::ptr::null_mut::<rt::c_void>(), 0, Some(BackingStore::empty_deleter), std::ptr::null_mut::<rt::c_void>()));
    let buffer = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store));
    check!(
        Maybe::<bool>::from_just_move(&mut Object::set(
            Local::<Object>::arrow(&Context::global(LocalContext::arrow(env))),
            LocalContext::local(env),
            Local::<Value>::from_local(v8_str(c"buffer".as_ptr())),
            Local::<Value>::from_local_array_buffer(buffer)
        )),
        c"env->Global()->Set(env.local(), v8_str(\"buffer\"), buffer).FromJust()"
    );
    let result = compile_run_checked(isolate, c"const view = new Int32Array(buffer);view[0] = 14;view[0];".as_ptr());
    check_eq!(
        0,
        Maybe::<i32>::from_just_move(&mut Value::int32_value(
            Local::<Value>::arrow(&raw const result),
            LocalContext::local(env)
        )),
        c"0 == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_backing_store_null_data() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA.p(),
        Some(test_array_buffer_new_backing_store_null_data),
        c"ArrayBuffer_NewBackingStore_NullData".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_null_data() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA.p(),
        Some(test_array_buffer_new_backing_store_null_data),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_NewBackingStore_NullData".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyAllocator {
    pub base: ArrayBufferAllocator,
    pub allocator: unique_ptr<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>,
    pub allocation_count: usize,
}

impl DummyAllocator {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ArrayBufferAllocator::new(),
            allocator: unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::with_p(
                ArrayBufferAllocator::new_default_allocator(),
            ),
            allocation_count: 0,
        };
        this.base.vptr = rt::table!(DUMMY_ALLOCATOR_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(Self::allocation_count(this), 0);
        rt::check!(_cmp, v8_fatal, c"allocation_count() == 0");
        unique_ptr::<ArrayBufferAllocator, default_delete<ArrayBufferAllocator>>::destroy::<(), (), ()>(
            &raw mut (*this).allocator,
        );
        ArrayBufferAllocator::destroy(this as *mut ArrayBufferAllocator);
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        (*this).allocation_count = (*this).allocation_count.wrapping_add(1);
        ArrayBufferAllocator::allocate((*this).allocator.arrow(), length)
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        (*this).allocation_count = (*this).allocation_count.wrapping_add(1);
        ArrayBufferAllocator::allocate_uninitialized((*this).allocator.arrow(), length)
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        (*this).allocation_count = (*this).allocation_count.wrapping_sub(1);
        ArrayBufferAllocator::free((*this).allocator.arrow(), data, length);
    }

    #[inline]
    pub unsafe fn allocation_count(this: *const Self) -> usize { (*this).allocation_count }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyAllocatorVtable {
    pub destroy: unsafe fn(*mut DummyAllocator),
    pub delete: unsafe fn(*mut DummyAllocator),
    pub allocate: unsafe fn(*mut DummyAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut DummyAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut DummyAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const DummyAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut DummyAllocator) -> *mut PageAllocator,
}

#[cfg(feature = "cctest")]
pub static DUMMY_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<DummyAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DummyAllocatorVtable {
        destroy: DummyAllocator::destroy,
        delete: |p0| unsafe {
            DummyAllocator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: DummyAllocator::allocate,
        allocate_uninitialized: DummyAllocator::allocate_uninitialized,
        free: DummyAllocator::free,
        max_allocation_size: |p0| unsafe {
            ArrayBufferAllocator::max_allocation_size(p0 as *const ArrayBufferAllocator)
        },
        get_page_allocator: |p0| unsafe { ArrayBufferAllocator::get_page_allocator(p0 as *mut ArrayBufferAllocator) },
    },
},));

#[cfg(feature = "cctest")]
rt::forward!(DummyAllocator as v8_maybe::New: new() -> Self = Self::new);
rt::forward!(DummyAllocator as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_hold_allocator_alive_until_isolate_shutdown() {
    rt::scoped!(shared_ptr<DummyAllocator>, allocator = make_shared_2::<DummyAllocator>());
    rt::scoped!(weak_ptr<DummyAllocator>, allocator_weak = weak_ptr::<DummyAllocator>::from_shared_ptr(allocator));
    rt::object!(create_params = CreateParams::construct());
    <shared_ptr<ArrayBufferAllocator>>::assign_shared_ptr_copy::<DummyAllocator>(
        &raw mut (*create_params).array_buffer_allocator_shared,
        allocator,
    );
    let isolate = Isolate::make(create_params);
    Isolate::enter(isolate);
    <shared_ptr<DummyAllocator>>::reset(&raw mut allocator);
    <shared_ptr<ArrayBufferAllocator>>::reset(&raw mut (*create_params).array_buffer_allocator_shared);
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        DummyAllocator::allocation_count(
            rt::scoped(weak_ptr::<DummyAllocator>::lock(&raw const allocator_weak)).0.arrow(),
        ),
        0,
    );
    rt::check!(_cmp, v8_fatal, c"allocator_weak.lock()->allocation_count() == 0");
    {
        // Create an ArrayBuffer and do not garbage collect it. This should make
        // the allocator be released automatically once the Isolate is disposed.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>())
            ))
        );
        ArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
        // This should be inside the HandleScope, so that we can be sure that
        // the allocation is not garbage collected yet.
        check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(
            DummyAllocator::allocation_count(
                rt::scoped(weak_ptr::<DummyAllocator>::lock(&raw const allocator_weak)).0.arrow(),
            ),
            1,
        );
        rt::check!(_cmp, v8_fatal, c"allocator_weak.lock()->allocation_count() == 1");
    }
    Isolate::exit(isolate);
    Isolate::dispose(isolate);
    check!(allocator_weak.expired(), c"allocator_weak.expired()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_UNTIL_ISOLATE_SHUTDOWN: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_hold_allocator_alive_until_isolate_shutdown() {
    CcTest::construct(
        REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_UNTIL_ISOLATE_SHUTDOWN.p(),
        Some(test_backing_store_hold_allocator_alive_until_isolate_shutdown),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_HoldAllocatorAlive_UntilIsolateShutdown".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_UNTIL_ISOLATE_SHUTDOWN.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_hold_allocator_alive_after_isolate_shutdown() {
    rt::scoped!(shared_ptr<DummyAllocator>, allocator = make_shared_2::<DummyAllocator>());
    rt::scoped!(weak_ptr<DummyAllocator>, allocator_weak = weak_ptr::<DummyAllocator>::from_shared_ptr(allocator));
    rt::object!(create_params = CreateParams::construct());
    <shared_ptr<ArrayBufferAllocator>>::assign_shared_ptr_copy::<DummyAllocator>(
        &raw mut (*create_params).array_buffer_allocator_shared,
        allocator,
    );
    let isolate = Isolate::make(create_params);
    Isolate::enter(isolate);
    <shared_ptr<DummyAllocator>>::reset(&raw mut allocator);
    <shared_ptr<ArrayBufferAllocator>>::reset(&raw mut (*create_params).array_buffer_allocator_shared);
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        DummyAllocator::allocation_count(
            rt::scoped(weak_ptr::<DummyAllocator>::lock(&raw const allocator_weak)).0.arrow(),
        ),
        0,
    );
    rt::check!(_cmp, v8_fatal, c"allocator_weak.lock()->allocation_count() == 0");
    rt::scoped!(shared_ptr<BackingStore>, backing_store = <shared_ptr<BackingStore>>::new());
    {
        // Create an ArrayBuffer and do not garbage collect it. This should make
        // the allocator be released automatically once the Isolate is disposed.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                isolate,
                std::ptr::null_mut::<ExtensionConfiguration>(),
                MaybeLocal::<ObjectTemplate>::new(),
                MaybeLocal::<Value>::new(),
                DeserializeInternalFieldsCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                std::ptr::null_mut::<MicrotaskQueue>(),
                DeserializeContextDataCallback::new(None, std::ptr::null_mut::<rt::c_void>()),
                DeserializeAPIWrapperCallback::new(None, std::ptr::null_mut::<rt::c_void>())
            ))
        );
        let ab = ArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
        <shared_ptr<BackingStore>>::assign_move(
            &raw mut backing_store,
            &mut rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0,
        );
    }
    Isolate::exit(isolate);
    Isolate::dispose(isolate);
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    let _cmp = cmp_eq_impl_i32_lhs::<usize>(
        DummyAllocator::allocation_count(
            rt::scoped(weak_ptr::<DummyAllocator>::lock(&raw const allocator_weak)).0.arrow(),
        ),
        1,
    );
    rt::check!(_cmp, v8_fatal, c"allocator_weak.lock()->allocation_count() == 1");
    <shared_ptr<BackingStore>>::reset(&raw mut backing_store);
    check!(allocator_weak.expired(), c"allocator_weak.expired()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_AFTER_ISOLATE_SHUTDOWN: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_hold_allocator_alive_after_isolate_shutdown() {
    CcTest::construct(
        REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_AFTER_ISOLATE_SHUTDOWN.p(),
        Some(test_backing_store_hold_allocator_alive_after_isolate_shutdown),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_HoldAllocatorAlive_AfterIsolateShutdown".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_AFTER_ISOLATE_SHUTDOWN.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullptrAllocator {
    pub base: ArrayBufferAllocator,
}

impl NullptrAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ArrayBufferAllocator::new() };
        this.base.vptr = rt::table!(NULLPTR_ALLOCATOR_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ArrayBufferAllocator::destroy(this as *mut ArrayBufferAllocator); }
}

rt::forward!(NullptrAllocator as v8_maybe::New: new() -> Self = Self::new);

impl NullptrAllocator {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, length: usize) -> *mut rt::c_void {
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(length, 0);
        rt::check!(_cmp, v8_fatal, c"length == 0");
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(this: *mut Self, length: usize) -> *mut rt::c_void {
        let _cmp = cmp_eq_impl_i32_lhs::<usize>(length, 0);
        rt::check!(_cmp, v8_fatal, c"length == 0");
        std::ptr::null_mut::<rt::c_void>()
    }

    #[inline]
    pub unsafe fn free(this: *mut Self, data: *mut rt::c_void, length: usize) {
        let _cmp = cmp_eq_impl_ptr_mutrtcvoid::<rt::c_void>(data, std::ptr::null_mut::<rt::c_void>());
        rt::check!(_cmp, v8_fatal, c"data == nullptr");
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullptrAllocatorVtable {
    pub destroy: unsafe fn(*mut NullptrAllocator),
    pub delete: unsafe fn(*mut NullptrAllocator),
    pub allocate: unsafe fn(*mut NullptrAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut NullptrAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut NullptrAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const NullptrAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut NullptrAllocator) -> *mut PageAllocator,
}

#[cfg(not(feature = "libv8.so"))]
pub static NULLPTR_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<NullptrAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NullptrAllocatorVtable {
        destroy: NullptrAllocator::destroy,
        delete: |p0| unsafe {
            NullptrAllocator::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        allocate: NullptrAllocator::allocate,
        allocate_uninitialized: NullptrAllocator::allocate_uninitialized,
        free: NullptrAllocator::free,
        max_allocation_size: |p0| unsafe {
            ArrayBufferAllocator::max_allocation_size(p0 as *const ArrayBufferAllocator)
        },
        get_page_allocator: |p0| unsafe { ArrayBufferAllocator::get_page_allocator(p0 as *mut ArrayBufferAllocator) },
    },
},));

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_release_allocator_nullptr_backing_store() {
    rt::scoped!(shared_ptr<NullptrAllocator>, allocator = make_shared_2::<NullptrAllocator>());
    rt::scoped!(weak_ptr<NullptrAllocator>, allocator_weak = weak_ptr::<NullptrAllocator>::from_shared_ptr(allocator));
    rt::object!(create_params = CreateParams::construct());
    <shared_ptr<ArrayBufferAllocator>>::assign_shared_ptr_copy::<NullptrAllocator>(
        &raw mut (*create_params).array_buffer_allocator_shared,
        allocator,
    );
    let isolate = Isolate::make(create_params);
    Isolate::enter(isolate);
    <shared_ptr<NullptrAllocator>>::reset(&raw mut allocator);
    <shared_ptr<ArrayBufferAllocator>>::reset(&raw mut (*create_params).array_buffer_allocator_shared);
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    {
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = <shared_ptr<BackingStore>>::from_unique_ptr(
                &mut rt::scoped(ArrayBuffer::new_backing_store(
                    isolate,
                    0,
                    BackingStoreInitializationMode::ZeroInitialized,
                    BackingStoreOnFailureMode::OutOfMemory
                ))
                .0
            )
        );
        // This should release a reference to the allocator, even though the
        // buffer is empty/nullptr.
        <shared_ptr<BackingStore>>::reset(&raw mut backing_store);
    }
    Isolate::exit(isolate);
    Isolate::dispose(isolate);
    check!(allocator_weak.expired(), c"allocator_weak.expired()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_RELEASE_ALLOCATOR_NULLPTR_BACKING_STORE: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_release_allocator_nullptr_backing_store() {
    CcTest::construct(
        REGISTER_TEST_BACKING_STORE_RELEASE_ALLOCATOR_NULLPTR_BACKING_STORE.p(),
        Some(test_backing_store_release_allocator_nullptr_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"BackingStore_ReleaseAllocator_NullptrBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_RELEASE_ALLOCATOR_NULLPTR_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_resizable() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let rab = compile_run_str(RAB_SOURCE.p() as *const i8).as_array_buffer();
    check!(
        BackingStore::is_resizable_by_user_java_script(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const rab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"rab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        32,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const rab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"32 == rab->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        1024,
        ArrayBufferBase::max_byte_length(Local::<ArrayBuffer>::arrow(&raw const rab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"1024 == rab->MaxByteLength()");
    let gsab = compile_run_str(GSAB_SOURCE.p() as *const i8).as_shared_array_buffer();
    check!(
        BackingStore::is_resizable_by_user_java_script(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<SharedArrayBuffer>::arrow(&raw const gsab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"gsab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        32,
        ArrayBufferBase::byte_length(Local::<SharedArrayBuffer>::arrow(&raw const gsab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"32 == gsab->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        1024,
        ArrayBufferBase::max_byte_length(Local::<SharedArrayBuffer>::arrow(&raw const gsab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"1024 == gsab->MaxByteLength()");
    check_eq_3!(
        ArrayBufferBase::max_byte_length(Local::<SharedArrayBuffer>::arrow(&raw const gsab) as *const ArrayBufferBase),
        BackingStore::max_byte_length(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<SharedArrayBuffer>::arrow(&raw const gsab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"gsab->MaxByteLength() == gsab->GetBackingStore()->MaxByteLength()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_RESIZABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_resizable() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_RESIZABLE.p(),
        Some(test_array_buffer_resizable),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_Resizable".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_RESIZABLE.p());
}

pub static RAB_SOURCE: rt::Const<[i8; 46]> =
    rt::Const::new(rt::chars(b"new ArrayBuffer(32, { maxByteLength: 1024 });"));

pub static GSAB_SOURCE: rt::Const<[i8; 52]> =
    rt::Const::new(rt::chars(b"new SharedArrayBuffer(32, { maxByteLength: 1024 });"));

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_fixed_length() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Fixed-length ArrayBuffers' byte length are equal to their max byte length.
    let ab = compile_run_str(c"new ArrayBuffer(32);".as_ptr()).as_array_buffer();
    check!(
        !BackingStore::is_resizable_by_user_java_script(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"!ab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        32,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"32 == ab->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        32,
        ArrayBufferBase::max_byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"32 == ab->MaxByteLength()");
    check_eq_3!(
        ArrayBufferBase::max_byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        BackingStore::max_byte_length(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"ab->MaxByteLength() == ab->GetBackingStore()->MaxByteLength()"
    );
    let sab = compile_run_str(c"new SharedArrayBuffer(32);".as_ptr()).as_shared_array_buffer();
    check!(
        !BackingStore::is_resizable_by_user_java_script(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<SharedArrayBuffer>::arrow(&raw const sab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"!sab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        32,
        ArrayBufferBase::byte_length(Local::<SharedArrayBuffer>::arrow(&raw const sab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"32 == sab->ByteLength()");
    let _cmp = cmp_eq_impl_i32_usize(
        32,
        ArrayBufferBase::max_byte_length(Local::<SharedArrayBuffer>::arrow(&raw const sab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"32 == sab->MaxByteLength()");
    check_eq_3!(
        ArrayBufferBase::max_byte_length(Local::<SharedArrayBuffer>::arrow(&raw const sab) as *const ArrayBufferBase),
        BackingStore::max_byte_length(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<SharedArrayBuffer>::arrow(&raw const sab) as *mut ArrayBufferBase
            ))
            .0
            .arrow()
        ),
        c"sab->MaxByteLength() == sab->GetBackingStore()->MaxByteLength()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_FIXED_LENGTH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_fixed_length() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_FIXED_LENGTH.p(),
        Some(test_array_buffer_fixed_length),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_FixedLength".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_FIXED_LENGTH.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_data_api_with_empty_external() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 0, BackingStoreInitializationMode::ZeroInitialized);
    let empty_buffer_ptr = empty_backing_store_buffer();
    let _cmp = cmp_eq_impl_void(
        empty_buffer_ptr,
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"empty_buffer_ptr == ab->Data()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab->ByteLength()");
    let _cmp = cmp_eq_impl_void(
        empty_buffer_ptr,
        BackingStore::data(
            rt::scoped(ArrayBufferBase::get_backing_store(
                Local::<ArrayBuffer>::arrow(&raw const ab) as *mut ArrayBufferBase
            ))
            .0
            .arrow(),
        ),
    );
    rt::check!(_cmp, v8_fatal, c"empty_buffer_ptr == ab->GetBackingStore()->Data()");
    // Repeat test to make sure that accessing the backing store buffer hasn't
    // changed what the AB's Data method returns.
    let _cmp = cmp_eq_impl_void(
        empty_buffer_ptr,
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"empty_buffer_ptr == ab->Data()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab->ByteLength()");
    let buffer = ArrayBufferAllocator::allocate(CcTest::array_buffer_allocator(), 1);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(buffer, 0, Some(BackingStore::empty_deleter), std::ptr::null_mut::<rt::c_void>()));
    let ab2 = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store));
    let _cmp = cmp_eq_impl_void(
        buffer,
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"buffer == ab2->Data()");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::byte_length(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab->ByteLength()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_data_api_with_empty_external() {
    RegisterThreadedTest::construct(
        REGISTER_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL.p(),
        Some(test_array_buffer_data_api_with_empty_external),
        c"ArrayBuffer_DataApiWithEmptyExternal".as_ptr(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_data_api_with_empty_external() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL.p(),
        Some(test_array_buffer_data_api_with_empty_external),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DataApiWithEmptyExternal".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_content(source: *const i8, expected: *mut rt::c_void) {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let view = Local::<ArrayBufferView>::cast(compile_run_str(source));
    rt::local!(buffer, [u8; JSTypedArray::MAX_SIZE_IN_HEAP]);
    let mut storage = <span<u8>>::from_arr::<64>(buffer);
    storage = ArrayBufferView::get_contents(Local::<ArrayBufferView>::arrow(&raw const view), storage);
    check_eq_3!(
        ArrayBufferView::byte_length(Local::<ArrayBufferView>::arrow(&raw const view)),
        storage.size(),
        c"view->ByteLength() == storage.size()"
    );
    if !expected.is_null() {
        check_eq!(
            0,
            rt::memcmp(
                storage.data() as *const rt::c_void,
                expected,
                ArrayBufferView::byte_length(Local::<ArrayBufferView>::arrow(&raw const view))
            ),
            c"0 == memcmp(storage.data(), expected, view->ByteLength())"
        );
    } else {
        let _cmp = cmp_eq_impl_i32_usize(0, storage.size());
        rt::check!(_cmp, v8_fatal, c"0 == storage.size()");
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_uint8() {
    let source: *const i8 = c"new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8, 9])".as_ptr();
    let mut expected: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT8: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_uint8() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT8.p(),
        Some(test_array_buffer_view_get_contents_small_uint8),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallUint8".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT8.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_uint8() {
    let source: *const i8 =
        c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}array".as_ptr();
    rt::local!(expected, [u8; 100]);
    for i in 0..100u8 {
        *(expected as *mut u8).offset(i as isize) = i;
    }
    test_array_buffer_view_get_content(source, expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT8: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_uint8() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT8.p(),
        Some(test_array_buffer_view_get_contents_large_uint8),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeUint8".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT8.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_uint8_view() {
    let source: *const i8 = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new Uint8Array(array.buffer, 70, 9)".as_ptr();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT8_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_uint8_view() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT8_VIEW.p(),
        Some(test_array_buffer_view_get_contents_uint8_view),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsUint8View".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT8_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_uint32() {
    let source: *const i8 = c"new Uint16Array([1, 2, 3, 4, 5, 6, 7, 8, 9])".as_ptr();
    let mut expected: [u16; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT32: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_uint32() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT32.p(),
        Some(test_array_buffer_view_get_contents_small_uint32),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallUint32".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT32.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_uint16() {
    let source: *const i8 =
        c"let array = new Uint16Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}array".as_ptr();
    rt::local!(expected, [u16; 100]);
    for i in 0..100u16 {
        *(expected as *mut u16).offset(i as isize) = i;
    }
    test_array_buffer_view_get_content(source, expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT16: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_uint16() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT16.p(),
        Some(test_array_buffer_view_get_contents_large_uint16),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeUint16".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT16.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_uint16_view() {
    let source: *const i8 = c"let array = new Uint16Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new Uint16Array(array.buffer, 140, 9)".as_ptr();
    let mut expected: [u16; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT16_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_uint16_view() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT16_VIEW.p(),
        Some(test_array_buffer_view_get_contents_uint16_view),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsUint16View".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT16_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_data_view() {
    let source: *const i8 =
        c"let array = new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8, 9]);new DataView(array.buffer)".as_ptr();
    let mut expected: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_data_view() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_DATA_VIEW.p(),
        Some(test_array_buffer_view_get_contents_small_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_data_view() {
    let source: *const i8 =
        c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(array.buffer)"
            .as_ptr();
    rt::local!(expected, [u8; 100]);
    for i in 0..100u8 {
        *(expected as *mut u8).offset(i as isize) = i;
    }
    test_array_buffer_view_get_content(source, expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_data_view() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_DATA_VIEW.p(),
        Some(test_array_buffer_view_get_contents_large_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_data_view_with_offset() {
    let source: *const i8 = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(array.buffer, 70, 9)".as_ptr();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DATA_VIEW_WITH_OFFSET: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_data_view_with_offset() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DATA_VIEW_WITH_OFFSET.p(),
        Some(test_array_buffer_view_get_contents_data_view_with_offset),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsDataViewWithOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DATA_VIEW_WITH_OFFSET.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_resizable_data_view() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(10, {maxByteLength: 20});let array = new Uint8Array(rsab);for (let i = 0; i < 10; ++i) {  array[i] = i;}new DataView(rsab)".as_ptr();
    let mut expected: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_RESIZABLE_DATA_VIEW: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_resizable_data_view() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_RESIZABLE_DATA_VIEW.p(),
        Some(test_array_buffer_view_get_contents_small_resizable_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsSmallResizableDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_RESIZABLE_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_resizable_typed_array() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(8, {maxByteLength: 8});let array = new Uint8Array(rsab);for (let i = 0; i < 8; ++i) {  array[i] = i;};array".as_ptr();
    let mut expected: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_TYPED_ARRAY: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_resizable_typed_array() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_TYPED_ARRAY.p(),
        Some(test_array_buffer_view_get_contents_resizable_typed_array),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsResizableTypedArray".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_TYPED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_resizable_data_view() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(100, {maxByteLength: 200});let array = new Uint8Array(rsab);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(rsab)".as_ptr();
    rt::local!(expected, [u8; 100]);
    for i in 0..100u8 {
        *(expected as *mut u8).offset(i as isize) = i;
    }
    test_array_buffer_view_get_content(source, expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_RESIZABLE_DATA_VIEW: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_resizable_data_view() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_RESIZABLE_DATA_VIEW.p(),
        Some(test_array_buffer_view_get_contents_large_resizable_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsLargeResizableDataView".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_RESIZABLE_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_resizable_data_view_with_offset() {
    let source: *const i8 = c"let rsab = new ArrayBuffer(100, {maxByteLength: 200});let array = new Uint8Array(rsab);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(rsab, 70, 9)".as_ptr();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, &raw mut expected as *mut rt::c_void);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_DATA_VIEW_WITH_OFFSET: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_resizable_data_view_with_offset() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_DATA_VIEW_WITH_OFFSET.p(),
        Some(test_array_buffer_view_get_contents_resizable_data_view_with_offset),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsResizableDataViewWithOffset".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_DATA_VIEW_WITH_OFFSET.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_detached() {
    let source: *const i8 = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}const data_view = new DataView(array.buffer);let buffer = array.buffer.transfer();data_view".as_ptr();
    test_array_buffer_view_get_content(source, std::ptr::null_mut::<rt::c_void>());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_detached() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DETACHED.p(),
        Some(test_array_buffer_view_get_contents_detached),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsDetached".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DETACHED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_out_of_bounds() {
    let source: *const i8 =
        c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); let ta = new Uint8Array(ab, 2); ab.resize(1); ta"
            .as_ptr();
    test_array_buffer_view_get_content(source, std::ptr::null_mut::<rt::c_void>());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_OUT_OF_BOUNDS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_out_of_bounds() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_OUT_OF_BOUNDS.p(),
        Some(test_array_buffer_view_get_contents_out_of_bounds),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferView_GetContentsOutOfBounds".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_OUT_OF_BOUNDS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_immutable_backing_store() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(isolate, 100, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::OutOfMemory));
    rt::check!(backing_store.to_bool(), v8_fatal, c"backing_store");
    let i_backing_store = backing_store.get() as *mut backing_store::BackingStore;
    backing_store::BackingStore::set_is_immutable(i_backing_store, true);
    rt::check!(
        *ImmutableFlag::to_bool(&backing_store::BackingStore::is_immutable(i_backing_store)),
        v8_fatal,
        c"i_backing_store->is_immutable()"
    );
    rt::scoped!(
        shared_ptr<BackingStore>,
        shared_backing_store = <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store)
    );
    let ab = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::new_copy(shared_backing_store));
    check!(
        ArrayBufferBase::is_immutable(Local::<ArrayBuffer>::arrow(&raw const ab) as *const ArrayBufferBase),
        c"ab->IsImmutable()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_IMMUTABLE_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_immutable_backing_store() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_IMMUTABLE_BACKING_STORE.p(),
        Some(test_array_buffer_immutable_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_ImmutableBackingStore".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_IMMUTABLE_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_copy_array_buffer_bytes() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab1 = ArrayBuffer::make_usize(isolate, 6, BackingStoreInitializationMode::ZeroInitialized);
    let ab2 = ArrayBuffer::make_usize(isolate, 4, BackingStoreInitializationMode::ZeroInitialized);
    rt::memcpy_inline(
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase),
        c"123456".as_ptr() as *const rt::c_void,
        6usize,
    );
    rt::memcpy_inline(
        ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
        c"ABCD".as_ptr() as *const rt::c_void,
        4usize,
    );
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            0,
            Local::<ArrayBufferBase>::from_local_array_buffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(0, 0, ab2, 0)");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            6,
            0,
            Local::<ArrayBufferBase>::from_local_array_buffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(6, 0, ab2, 6)");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            4,
            Local::<ArrayBufferBase>::from_local_array_buffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(0, 4, ab2, 6)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
            c"ABCD".as_ptr() as *const rt::c_void,
            4usize
        ),
        c"0 == std::memcmp(ab2->Data(), \"ABCD\", 4)"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        4,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local::<ArrayBufferBase>::from_local_array_buffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"4 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1234".as_ptr() as *const rt::c_void,
            4usize
        ),
        c"0 == std::memcmp(ab2->Data(), \"1234\", 4)"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local::<ArrayBufferBase>::from_local_array_buffer(ab2),
            2,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"2 == ab1->CopyArrayBufferBytes(0, 6, ab2, 2)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<ArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1212".as_ptr() as *const rt::c_void,
            4usize
        ),
        c"0 == std::memcmp(ab2->Data(), \"1212\", 4)"
    );
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const ab2), Local::<Value>::new()).check();
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local::<ArrayBufferBase>::from_local_array_buffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)");
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(isolate, 6, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::OutOfMemory));
    rt::check!(backing_store.to_bool(), v8_fatal, c"backing_store");
    let i_backing_store = backing_store.get() as *mut backing_store::BackingStore;
    backing_store::BackingStore::set_is_immutable(i_backing_store, true);
    rt::check!(
        *ImmutableFlag::to_bool(&backing_store::BackingStore::is_immutable(i_backing_store)),
        v8_fatal,
        c"i_backing_store->is_immutable()"
    );
    rt::scoped!(
        shared_ptr<BackingStore>,
        shared_backing_store = <shared_ptr<BackingStore>>::from_unique_ptr(&raw mut backing_store)
    );
    let ab3 = ArrayBuffer::make(isolate, <shared_ptr<BackingStore>>::new_copy(shared_backing_store));
    check!(
        ArrayBufferBase::is_immutable(Local::<ArrayBuffer>::arrow(&raw const ab3) as *const ArrayBufferBase),
        c"ab3->IsImmutable()"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<ArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local::<ArrayBufferBase>::from_local_array_buffer(ab3),
            0,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(0, 6, ab3, 0)");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_copy_array_buffer_bytes() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p(),
        Some(test_array_buffer_copy_array_buffer_bytes),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_CopyArrayBufferBytes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_copy_array_buffer_bytes() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab1 = SharedArrayBuffer::make_usize(isolate, 6, BackingStoreInitializationMode::ZeroInitialized);
    let ab2 = SharedArrayBuffer::make_usize(isolate, 4, BackingStoreInitializationMode::ZeroInitialized);
    rt::memcpy_inline(
        ArrayBufferBase::data(Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase),
        c"123456".as_ptr() as *const rt::c_void,
        6usize,
    );
    rt::memcpy_inline(
        ArrayBufferBase::data(Local::<SharedArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
        c"ABCD".as_ptr() as *const rt::c_void,
        4usize,
    );
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            0,
            Local::<ArrayBufferBase>::from_local_shared_array_buffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(0, 0, ab2, 0)");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            6,
            0,
            Local::<ArrayBufferBase>::from_local_shared_array_buffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(6, 0, ab2, 6)");
    let _cmp = cmp_eq_impl_i32_usize(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            4,
            Local::<ArrayBufferBase>::from_local_shared_array_buffer(ab2),
            6,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"0 == ab1->CopyArrayBufferBytes(0, 4, ab2, 6)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<SharedArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
            c"ABCD".as_ptr() as *const rt::c_void,
            4usize
        ),
        c"0 == std::memcmp(ab2->Data(), \"ABCD\", 4)"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        4,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local::<ArrayBufferBase>::from_local_shared_array_buffer(ab2),
            0,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"4 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<SharedArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1234".as_ptr() as *const rt::c_void,
            4usize
        ),
        c"0 == std::memcmp(ab2->Data(), \"1234\", 4)"
    );
    let _cmp = cmp_eq_impl_i32_usize(
        2,
        ArrayBufferBase::copy_array_buffer_bytes(
            Local::<SharedArrayBuffer>::arrow(&raw const ab1) as *const ArrayBufferBase,
            0,
            6,
            Local::<ArrayBufferBase>::from_local_shared_array_buffer(ab2),
            2,
        ),
    );
    rt::check!(_cmp, v8_fatal, c"2 == ab1->CopyArrayBufferBytes(0, 6, ab2, 2)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<SharedArrayBuffer>::arrow(&raw const ab2) as *const ArrayBufferBase),
            c"1212".as_ptr() as *const rt::c_void,
            4usize
        ),
        c"0 == std::memcmp(ab2->Data(), \"1212\", 4)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_copy_array_buffer_bytes() {
    CcTest::construct(
        REGISTER_TEST_SHARED_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p(),
        Some(test_shared_array_buffer_copy_array_buffer_bytes),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"SharedArrayBuffer_CopyArrayBufferBytes".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detach_callback_non_wrapped() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Detaching an unwrapped ArrayBuffer should not trigger the callback.
    Isolate::set_array_buffer_detach_callback(
        isolate,
        Some(|_: *mut Isolate, _: usize| {
            check!(false, c"false");
        }),
    );
    let unwrapped_ab = ArrayBuffer::make_usize(isolate, 16, BackingStoreInitializationMode::ZeroInitialized);
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const unwrapped_ab), Local::<Value>::new()).check();
    Isolate::set_array_buffer_detach_callback(isolate, None);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_NON_WRAPPED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detach_callback_non_wrapped() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_NON_WRAPPED.p(),
        Some(test_array_buffer_detach_callback_non_wrapped),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachCallback_NonWrapped".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_NON_WRAPPED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detach_callback_wrapped() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    Isolate::set_array_buffer_detach_callback(
        isolate,
        Some(|isolate: *mut Isolate, buffer: usize| {
            let buffer: Local<ArrayBuffer> = rt::same_bytes(buffer);
            let wrapper = Object::unwrap::<
                TestArrayBufferDetachCallbackWrappedWrapper,
                { cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG },
            >(isolate, &Local::<Object>::from_local_array_buffer(buffer));
            check_not_null!(wrapper, c"(wrapper) != nullptr");
            (*wrapper).detach_count = (*wrapper).detach_count.wrapping_add(1);
        }),
    );
    // Detaching a wrapped ArrayBuffer should trigger the callback once.
    let wrapped_ab = ArrayBuffer::make_usize(isolate, 16, BackingStoreInitializationMode::ZeroInitialized);
    let wrapper = make_garbage_collected::<
        TestArrayBufferDetachCallbackWrappedWrapper,
        AllocationDispatcher<TestArrayBufferDetachCallbackWrappedWrapper, { CanContainMixins::No as i32 }>,
        0,
    >(CppHeap::get_allocation_handle(Isolate::get_cpp_heap(isolate)));
    Object::wrap_first_v8_internal_wrappable_tag(
        isolate,
        &Local::<Object>::from_local_array_buffer(wrapped_ab),
        wrapper as *mut ObjectWrappable,
    );
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const wrapped_ab), Local::<Value>::new()).check();
    check_eq!(1, (*wrapper).detach_count, c"1 == wrapper->detach_count");
    // Detaching an already detached ArrayBuffer should not trigger the callback
    // again.
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&raw const wrapped_ab), Local::<Value>::new()).check();
    check_eq!(1, (*wrapper).detach_count, c"1 == wrapper->detach_count");
    Isolate::set_array_buffer_detach_callback(isolate, None);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detach_callback_wrapped() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED.p(),
        Some(test_array_buffer_detach_callback_wrapped),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBuffer_DetachCallback_Wrapped".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED.p());
}

impl TestArrayBufferDetachCallbackWrappedWrapper {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ObjectWrappable::new(), detach_count: 0 };
        this.base.base.vptr = rt::table!(TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED_WRAPPER_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_destroy(this: *mut Self) {
        ((**(this as *const *const TestArrayBufferDetachCallbackWrappedWrapperVtable)).destroy)(this)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ObjectWrappable::destroy(this as *mut ObjectWrappable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBufferDetachCallbackWrappedWrapper {
    pub base: ObjectWrappable,
    pub detach_count: i32,
}

impl TestArrayBufferDetachCallbackWrappedWrapper {
    #[inline]
    pub unsafe fn trace(this: *const Self, visitor: *mut Visitor) {}
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBufferDetachCallbackWrappedWrapperVtable {
    pub destroy: unsafe fn(*mut TestArrayBufferDetachCallbackWrappedWrapper),
    pub delete: unsafe fn(*mut TestArrayBufferDetachCallbackWrappedWrapper),
    pub get_human_readable_name: unsafe fn(*const TestArrayBufferDetachCallbackWrappedWrapper) -> *const i8,
    pub get_wrapper_type_info:
        unsafe fn(*const TestArrayBufferDetachCallbackWrappedWrapper) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe fn(*const TestArrayBufferDetachCallbackWrappedWrapper, *mut Visitor),
}

#[cfg(not(feature = "libv8.so"))]
pub static TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED_WRAPPER_VTABLE: rt::Const<(
    rt::VTable<TestArrayBufferDetachCallbackWrappedWrapperVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestArrayBufferDetachCallbackWrappedWrapperVtable {
        destroy: TestArrayBufferDetachCallbackWrappedWrapper::destroy,
        delete: |p0| unsafe {
            TestArrayBufferDetachCallbackWrappedWrapper::destroy(p0);
            GarbageCollected::<ObjectWrappable>::operator_delete(p0 as *mut rt::c_void);
        },
        get_human_readable_name: |p0| unsafe { ObjectWrappable::get_human_readable_name(p0 as *const ObjectWrappable) },
        get_wrapper_type_info: |p0| unsafe { ObjectWrappable::get_wrapper_type_info(p0 as *const ObjectWrappable) },
        trace: TestArrayBufferDetachCallbackWrappedWrapper::trace,
    },
},));

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TestArrayBufferDetachCallbackWrappedWrapper as allocation::New: new() -> Self = Self::new);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(TestArrayBufferDetachCallbackWrappedWrapper as DynDestroy: dyn_destroy(this: *mut Self) = Self::dyn_destroy);

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_base_methods() {
    rt::object!(
        env = LocalContext::construct(
            std::ptr::null_mut::<ExtensionConfiguration>(),
            Local::<ObjectTemplate>::new(),
            Local::<Value>::new()
        )
    );
    let isolate = LocalContext::isolate(env);
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab = Local::<ArrayBufferBase>::from_local_array_buffer(ArrayBuffer::make_usize(
        isolate,
        8,
        BackingStoreInitializationMode::ZeroInitialized,
    ));
    let sab = Local::<ArrayBufferBase>::from_local_shared_array_buffer(SharedArrayBuffer::make_usize(
        isolate,
        8,
        BackingStoreInitializationMode::ZeroInitialized,
    ));
    check!(
        Value::is_array_buffer_base(Local::<ArrayBufferBase>::arrow(&raw const ab) as *const Value),
        c"ab->IsArrayBufferBase()"
    );
    check!(
        Value::is_array_buffer(Local::<ArrayBufferBase>::arrow(&raw const ab) as *const Value),
        c"ab->IsArrayBuffer()"
    );
    check!(
        !Value::is_shared_array_buffer(Local::<ArrayBufferBase>::arrow(&raw const ab) as *const Value),
        c"!ab->IsSharedArrayBuffer()"
    );
    check!(!ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&raw const ab)), c"!ab->IsShared()");
    check!(ArrayBufferBase::is_detachable(Local::<ArrayBufferBase>::arrow(&raw const ab)), c"ab->IsDetachable()");
    check!(!ArrayBufferBase::was_detached(Local::<ArrayBufferBase>::arrow(&raw const ab)), c"!ab->WasDetached()");
    check!(!ArrayBufferBase::is_immutable(Local::<ArrayBufferBase>::arrow(&raw const ab)), c"!ab->IsImmutable()");
    check!(
        !ArrayBufferBase::is_resizable_by_user_java_script(Local::<ArrayBufferBase>::arrow(&raw const ab)),
        c"!ab->IsResizableByUserJavaScript()"
    );
    let _cmp = cmp_eq_impl_u32(8, ArrayBufferBase::byte_length(Local::<ArrayBufferBase>::arrow(&raw const ab)));
    rt::check!(_cmp, v8_fatal, c"8u == ab->ByteLength()");
    let _cmp = cmp_eq_impl_u32(8, ArrayBufferBase::max_byte_length(Local::<ArrayBufferBase>::arrow(&raw const ab)));
    rt::check!(_cmp, v8_fatal, c"8u == ab->MaxByteLength()");
    check!(
        Value::is_array_buffer_base(Local::<ArrayBufferBase>::arrow(&raw const sab) as *const Value),
        c"sab->IsArrayBufferBase()"
    );
    check!(
        !Value::is_array_buffer(Local::<ArrayBufferBase>::arrow(&raw const sab) as *const Value),
        c"!sab->IsArrayBuffer()"
    );
    check!(
        Value::is_shared_array_buffer(Local::<ArrayBufferBase>::arrow(&raw const sab) as *const Value),
        c"sab->IsSharedArrayBuffer()"
    );
    check!(ArrayBufferBase::is_shared(Local::<ArrayBufferBase>::arrow(&raw const sab)), c"sab->IsShared()");
    check!(!ArrayBufferBase::is_detachable(Local::<ArrayBufferBase>::arrow(&raw const sab)), c"!sab->IsDetachable()");
    check!(!ArrayBufferBase::was_detached(Local::<ArrayBufferBase>::arrow(&raw const sab)), c"!sab->WasDetached()");
    check!(!ArrayBufferBase::is_immutable(Local::<ArrayBufferBase>::arrow(&raw const sab)), c"!sab->IsImmutable()");
    check!(
        !ArrayBufferBase::is_resizable_by_user_java_script(Local::<ArrayBufferBase>::arrow(&raw const sab)),
        c"!sab->IsResizableByUserJavaScript()"
    );
    let _cmp = cmp_eq_impl_u32(8, ArrayBufferBase::byte_length(Local::<ArrayBufferBase>::arrow(&raw const sab)));
    rt::check!(_cmp, v8_fatal, c"8u == sab->ByteLength()");
    let _cmp = cmp_eq_impl_u32(8, ArrayBufferBase::max_byte_length(Local::<ArrayBufferBase>::arrow(&raw const sab)));
    rt::check!(_cmp, v8_fatal, c"8u == sab->MaxByteLength()");
    check!(
        !Value::is_array_buffer_base(Local::<Primitive>::arrow(&undefined(isolate)) as *const Value),
        c"!v8::Undefined(isolate)->IsArrayBufferBase()"
    );
    check!(
        !BackingStore::is_shared(
            rt::scoped(ArrayBufferBase::get_backing_store(Local::<ArrayBufferBase>::arrow(&raw const ab))).0.arrow()
        ),
        c"!ab->GetBackingStore()->IsShared()"
    );
    check!(
        BackingStore::is_shared(
            rt::scoped(ArrayBufferBase::get_backing_store(Local::<ArrayBufferBase>::arrow(&raw const sab))).0.arrow()
        ),
        c"sab->GetBackingStore()->IsShared()"
    );
    rt::memcpy_inline(
        ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&raw const ab)),
        c"12345678".as_ptr() as *const rt::c_void,
        8usize,
    );
    let _cmp = cmp_eq_impl_u32(
        8,
        ArrayBufferBase::copy_array_buffer_bytes(Local::<ArrayBufferBase>::arrow(&raw const ab), 0, 8, sab, 0),
    );
    rt::check!(_cmp, v8_fatal, c"8u == ab->CopyArrayBufferBytes(0, 8, sab, 0)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&raw const sab)),
            c"12345678".as_ptr() as *const rt::c_void,
            8usize
        ),
        c"0 == std::memcmp(sab->Data(), \"12345678\", 8)"
    );
    rt::memcpy_inline(
        ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&raw const sab)),
        c"abcdefgh".as_ptr() as *const rt::c_void,
        8usize,
    );
    let _cmp = cmp_eq_impl_u32(
        8,
        ArrayBufferBase::copy_array_buffer_bytes(Local::<ArrayBufferBase>::arrow(&raw const sab), 0, 8, ab, 0),
    );
    rt::check!(_cmp, v8_fatal, c"8u == sab->CopyArrayBufferBytes(0, 8, ab, 0)");
    check_eq!(
        0,
        rt::memcmp(
            ArrayBufferBase::data(Local::<ArrayBufferBase>::arrow(&raw const ab)),
            c"abcdefgh".as_ptr() as *const rt::c_void,
            8usize
        ),
        c"0 == std::memcmp(ab->Data(), \"abcdefgh\", 8)"
    );
    ArrayBuffer::detach_with_key(Local::<ArrayBuffer>::arrow(&ab.as_array_buffer()), Local::<Value>::new()).check();
    check!(ArrayBufferBase::was_detached(Local::<ArrayBufferBase>::arrow(&raw const ab)), c"ab->WasDetached()");
    let _cmp = cmp_eq_impl_u32(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(Local::<ArrayBufferBase>::arrow(&raw const sab), 0, 8, ab, 0),
    );
    rt::check!(_cmp, v8_fatal, c"0u == sab->CopyArrayBufferBytes(0, 8, ab, 0)");
    let _cmp = cmp_eq_impl_u32(
        0,
        ArrayBufferBase::copy_array_buffer_bytes(Local::<ArrayBufferBase>::arrow(&raw const ab), 0, 8, sab, 0),
    );
    rt::check!(_cmp, v8_fatal, c"0u == ab->CopyArrayBufferBytes(0, 8, sab, 0)");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_BASE_METHODS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_base_methods() {
    CcTest::construct(
        REGISTER_TEST_ARRAY_BUFFER_BASE_METHODS.p(),
        Some(test_array_buffer_base_methods),
        c"../../test/cctest/test-api-array-buffer.cc".as_ptr(),
        c"ArrayBufferBase_Methods".as_ptr(),
        true,
        true,
        std::ptr::null::<i8>(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_BASE_METHODS.p());
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/test/cctest/test_api_array_buffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
