// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-array-buffer.cc

use crate::include::v8_maybe;
use crate::include::cppgc::allocation;
use crate::include::cppgc::garbage_collected::GarbageCollected;
use crate::include::cppgc::visitor::Visitor;
use crate::include::v8_array_buffer::{
    ArrayBuffer, ArrayBufferAllocator, ArrayBufferBase, BackingStore, DataView, SharedArrayBuffer,
};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_object::{Object, ObjectWrappable, ObjectWrapperTypeInfo};
use crate::include::v8_platform::PageAllocator;
use crate::include::v8_sandbox::cpp_heap_pointer_tag;
use crate::include::v8_typed_array::TypedArray;
use crate::lib::array::array;
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base, atomic};
use crate::lib::memory::{default_delete, shared_ptr, unique_ptr};
use crate::src::base::logging::{check, check_eq, check_eq_3, check_not_null, v8_fatal};
use crate::src::execution::isolate;
use crate::src::objects::backing_store;
use rt::{Place as _, Ptr, Text as _};
use std::ptr;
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
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_i32;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_typed_array;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::allocation::make_garbage_collected;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::trace_trait::Trace;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::{ArrayBufferView, BackingStoreInitializationMode, BackingStoreOnFailureMode};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_context::{Context, ContextScope};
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
use crate::include::v8_object::EMBEDDER_DATA_TYPE_TAG_DEFAULT;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_primitive::undefined;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_snapshot::{
    DeserializeAPIWrapperCallback, DeserializeContextDataCallback, DeserializeInternalFieldsCallback,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_typed_array::{
    Float32Array, Float64Array, Int16Array, Int32Array, Int8Array, Uint16Array, Uint32Array, Uint8Array,
    Uint8ClampedArray,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{make_shared, weak_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::span::span;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorArrayBuffer;
#[cfg(not(feature = "libv8.so"))]
use crate::src::api::api::Utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::{check_5, check_eq_2, check_ge, check_null};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::macros::{Use, use_2};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::strings::snprintf;
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::heap::DisableConservativeStackScanningScopeForTesting;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::js_array_buffer::JSTypedArray;
#[cfg(not(feature = "libv8.so"))]
use crate::src::sandbox::sandbox::empty_backing_store_buffer;

// Too large ArrayBuffer.

pub static UNREASONABLE_SIZE: rt::Global<usize> = rt::Global::new(1 << 53);

pub unsafe fn check_data_view_is_detached(dv: Local<DataView>) {
    check_eq!(0, dv.byte_length() as i32, c"0 == static_cast<int>(dv->ByteLength())");
    check_eq!(0, dv.byte_offset() as i32, c"0 == static_cast<int>(dv->ByteOffset())");
}

pub unsafe fn check_is_detached(ta: Local<TypedArray>) {
    check_eq!(0, ta.byte_length() as i32, c"0 == static_cast<int>(ta->ByteLength())");
    check_eq!(0, ta.length() as i32, c"0 == static_cast<int>(ta->Length())");
    check_eq!(0, ta.byte_offset() as i32, c"0 == static_cast<int>(ta->ByteOffset())");
}

#[cfg(feature = "cctest")]
pub unsafe fn check_is_typed_array_var_detached(name: Ptr<i8>) {
    rt::local!(source, array<i8, 1024>);
    snprintf(
        span::from_array_mut(source),
        c"%s.byteLength == 0 && %s.byteOffset == 0 && %s.length == 0".p(),
        rt::va!(name, name, name),
    );
    check!(compile_run_str(source.data_mut()).is_true(), c"CompileRun(source.data())->IsTrue()");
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
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        <Local<ArrayBufferView> as NewFloat64Array<TypedArray>>::new(ta),
    );
    check_eq!(
        byte_offset,
        ta.arrow().cast::<ArrayBufferView>().byte_offset() as i32,
        c"byteOffset == static_cast<int>(ta->ByteOffset())"
    );
    check_eq!(
        length,
        ta.arrow().cast::<v8_typed_array::TypedArray>().length() as i32,
        c"length == static_cast<int>(ta->Length())"
    );
    check_eq!(
        length.wrapping_mul(ELEMENT_SIZE),
        ta.arrow().cast::<ArrayBufferView>().byte_length() as i32,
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
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(<Local<ArrayBufferView> as New<
        TypedArray,
    >>::new(ta));
    check_eq!(
        byte_offset,
        ta.arrow().cast::<ArrayBufferView>().byte_offset() as i32,
        c"byteOffset == static_cast<int>(ta->ByteOffset())"
    );
    check_eq!(
        length,
        ta.arrow().cast::<v8_typed_array::TypedArray>().length() as i32,
        c"length == static_cast<int>(ta->Length())"
    );
    check_eq!(
        length,
        ta.arrow().cast::<ArrayBufferView>().byte_length() as i32,
        c"length * kElementSize == static_cast<int>(ta->ByteLength())"
    );
    ta
}

pub unsafe fn externalize(ab: Local<ArrayBuffer>) -> shared_ptr<BackingStore> {
    let mut backing_store = ab.get_backing_store();
    let _backing_store = rt::guard(backing_store.p());
    core::mem::forget(_backing_store);
    backing_store
}

pub unsafe fn externalize_shared_array_buffer(ab: Local<SharedArrayBuffer>) -> shared_ptr<BackingStore> {
    let mut backing_store = ab.get_backing_store();
    let _backing_store = rt::guard(backing_store.p());
    core::mem::forget(_backing_store);
    backing_store
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_api_internal_to_external() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check_internal_fields_are_zero::<_, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    check_eq_2!(1024, ab.byte_length(), c"1024 == ab->ByteLength()");
    invoke_major_gc(CcTest::heap());
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab));
    check_eq_2!(1024, backing_store.byte_length(), c"1024 == backing_store->ByteLength()");
    let data = backing_store.data().cast::<u8>();
    check_not_null!(data, c"(data) != nullptr");
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"ab".p())),
            Local::from_local_array_buffer(ab)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let mut result = compile_run_str(c"ab.byteLength".p());
    check_eq!(
        1024,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8 = new Uint8Array(ab);u8[0] = 0xFF;u8[1] = 0xAA;u8.length".p());
    check_eq!(
        1024,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    let _cmp = cmp_eq_impl_i32(0xFF, *data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xFF == data[0]");
    let _cmp = cmp_eq_impl_i32(0xAA, *data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xAA == data[1]");
    *data.add(0).m() = 0xCC;
    *data.add(1).m() = 0x11;
    result = compile_run_str(c"u8[0] + u8[1]".p());
    check_eq!(
        0xDD,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_api_internal_to_external() {
    REGISTER_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL
        .p()
        .construct(Some(test_array_buffer_api_internal_to_external), c"ArrayBuffer_ApiInternalToExternal".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_api_internal_to_external() {
    REGISTER_TEST_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p().construct(
        Some(test_array_buffer_api_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_ApiInternalToExternal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_api_maybe_new() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Reasonable-sized ArrayBuffer.
    let maybe_ab = ArrayBuffer::maybe_new(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check!(!maybe_ab.is_empty(), c"!maybe_ab.IsEmpty()");
    let ab = Local::cast_2(maybe_ab.to_local_checked());
    check_internal_fields_are_zero::<_, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    check_eq_2!(1024, ab.byte_length(), c"1024 == ab->ByteLength()");
    invoke_major_gc(CcTest::heap());
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab));
    check_eq_2!(1024, backing_store.byte_length(), c"1024 == backing_store->ByteLength()");
    let data = backing_store.data().cast::<u8>();
    check_not_null!(data, c"(data) != nullptr");
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"ab".p())),
            Local::from_local_array_buffer(ab)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let result = compile_run_str(c"ab.byteLength".p());
    check_eq!(
        1024,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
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
    REGISTER_ARRAY_BUFFER_API_MAYBE_NEW
        .p()
        .construct(Some(test_array_buffer_api_maybe_new), c"ArrayBuffer_ApiMaybeNew".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_API_MAYBE_NEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_api_maybe_new() {
    REGISTER_TEST_ARRAY_BUFFER_API_MAYBE_NEW.p().construct(
        Some(test_array_buffer_api_maybe_new),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_ApiMaybeNew".p(),
        true,
        true,
        Ptr::null(),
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
    pub underlying_allocator: Ptr<ArrayBufferAllocator>,
}

rt::derives!(RestrictedAllocator, base: ArrayBufferAllocator);

impl RestrictedAllocator {
    #[inline]
    pub unsafe fn new(limit: usize) -> Self {
        let mut this = Self {
            base: ArrayBufferAllocator::new(),
            limit,
            underlying_allocator: ArrayBufferAllocator::new_default_allocator(),
        };
        this.vptr = Ptr::new(rt::table!(RESTRICTED_ALLOCATOR_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.underlying_allocator.is_null() {
            self.underlying_allocator.delete();
        }
        ArrayBufferAllocator::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> { self.underlying_allocator.allocate(length) }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        self.underlying_allocator.allocate_uninitialized(length)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) { self.underlying_allocator.free(data, length); }

    #[inline]
    pub unsafe fn max_allocation_size(&self) -> usize { self.limit }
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
    unsafe fn destroy(this: *mut RestrictedAllocator) { RestrictedAllocator::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static RESTRICTED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<RestrictedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RestrictedAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
            allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
            free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
            max_allocation_size: |p0| unsafe { (*p0).max_allocation_size() },
            get_page_allocator: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
                p_.raw()
            },
        },
    },));

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_max_size() {
    rt::scoped!(RestrictedAllocator, allocator = RestrictedAllocator::new(32768));
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = allocator.p().cast();
    let isolate = Isolate::make(create_params);
    isolate.enter();
    {
        let heap = isolate.cast::<isolate::Isolate>().heap_mut();
        let gc_count = heap.gc_count();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(context = LocalContext::construct_with_isolate(isolate, Ptr::null(), Local::new(), Local::new()));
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
        let _cmp = cmp_eq_impl(gc_count, heap.gc_count());
        rt::check!(_cmp, v8_fatal, c"gc_count == heap->gc_count()");
    }
    isolate.exit();
    isolate.dispose();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_MAX_SIZE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_max_size() {
    REGISTER_TEST_ARRAY_BUFFER_MAX_SIZE.p().construct(
        Some(test_array_buffer_max_size),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_MaxSize".p(),
        true,
        true,
        Ptr::null(),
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
    pub remaining: atomic<usize, __atomic_base<usize>>,
    pub underlying_allocator: Ptr<ArrayBufferAllocator>,
}

rt::derives!(TotalAllocator, base: ArrayBufferAllocator);

impl TotalAllocator {
    #[inline]
    pub unsafe fn new(limit: usize) -> Self {
        let mut this = Self {
            base: ArrayBufferAllocator::new(),
            limit,
            remaining: atomic::from_value(limit),
            underlying_allocator: ArrayBufferAllocator::new_default_allocator(),
        };
        this.vptr = Ptr::new(rt::table!(TOTAL_ALLOCATOR_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn destroy(&self) {
        check!(self.remaining.load(MEMORY_ORDER_SEQ_CST) == self.limit, c"remaining_.load() == limit_");
        if !self.underlying_allocator.is_null() {
            self.underlying_allocator.delete();
        }
        ArrayBufferAllocator::destroy(self);
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        if length > self.remaining.load(MEMORY_ORDER_SEQ_CST) {
            return Ptr::null();
        }
        let result = self.underlying_allocator.allocate(length);
        self.update(0usize.wrapping_sub(length) as isize);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        if length > self.remaining.load(MEMORY_ORDER_SEQ_CST) {
            return Ptr::null();
        }
        let result = self.underlying_allocator.allocate_uninitialized(length);
        self.update(0usize.wrapping_sub(length) as isize);
        result
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        self.update(length as isize);
        self.underlying_allocator.free(data, length);
    }

    #[inline]
    pub unsafe fn max_allocation_size(&self) -> usize { self.limit }

    #[inline]
    pub unsafe fn update(&self, difference: isize) {
        loop {
            let mut previous = self.remaining.load(MEMORY_ORDER_SEQ_CST);
            let next = previous.wrapping_add(difference as usize);
            let success = self.remaining.compare_exchange_weak(previous.p(), next, MEMORY_ORDER_SEQ_CST);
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
    unsafe fn destroy(this: *mut TotalAllocator) { TotalAllocator::destroy(&*this) }
}

#[cfg(not(feature = "libv8.so"))]
pub static TOTAL_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<TotalAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TotalAllocatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
        allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
        free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
        max_allocation_size: |p0| unsafe { (*p0).max_allocation_size() },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
            p_.raw()
        },
    },
},));

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_total_size() {
    rt::scoped!(TotalAllocator, allocator = TotalAllocator::new(32768));
    rt::object!(create_params = CreateParams::construct());
    create_params.m().array_buffer_allocator = allocator.p().cast();
    let mut isolate = Isolate::make(create_params);
    isolate.enter();
    {
        let heap = isolate.cast::<isolate::Isolate>().heap_mut();
        let gc_count = heap.gc_count();
        let _scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(context = LocalContext::construct_with_isolate(isolate, Ptr::null(), Local::new(), Local::new()));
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
        let maybe_ab2 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
        check!(!maybe_ab2.is_empty(), c"!maybe_ab2.IsEmpty()");
        globals.emplace_back_with_2_args_2(isolate.p(), Ptr::to(&mut maybe_ab2.to_local_checked()));
        // The large allocations should be rejected without running a GC first.
        let _cmp = cmp_eq_impl(gc_count, heap.gc_count());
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
        let maybe_ab5 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
        check!(!maybe_ab5.is_empty(), c"!maybe_ab5.IsEmpty()");
        globals.emplace_back_with_2_args_2(isolate.p(), Ptr::to(&mut maybe_ab5.to_local_checked()));
        // The last allocation can't be done without a GC.
        let _cmp = cmp_lt_impl(gc_count, heap.gc_count());
        rt::check!(_cmp, v8_fatal, c"gc_count < heap->gc_count()");
        // Fails because of total size
        let maybe_ab6 = ArrayBuffer::maybe_new(isolate, 16384, BackingStoreInitializationMode::ZeroInitialized);
        check!(maybe_ab6.is_empty(), c"maybe_ab6.IsEmpty()");
    }
    isolate.exit();
    isolate.dispose();
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_TOTAL_SIZE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_total_size() {
    REGISTER_TEST_ARRAY_BUFFER_TOTAL_SIZE.p().construct(
        Some(test_array_buffer_total_size),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_TotalSize".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_TOTAL_SIZE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_js_internal_to_external() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut result = compile_run_str(
        c"var ab1 = new ArrayBuffer(2);var u8_a = new Uint8Array(ab1);u8_a[0] = 0xAA;u8_a[1] = 0xFF; u8_a.buffer".p(),
    );
    let ab1 = result.as_array_buffer();
    check_internal_fields_are_zero::<_, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab1);
    check_eq_2!(2, ab1.byte_length(), c"2 == ab1->ByteLength()");
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab1));
    result = compile_run_str(c"ab1.byteLength".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"2 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[0]".p());
    check_eq!(
        0xAA,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xAA == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[1]".p());
    check_eq!(
        0xFF,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8_b = new Uint8Array(ab1);u8_b[0] = 0xBB;u8_a[0]".p());
    check_eq!(
        0xBB,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xBB == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_b[1]".p());
    check_eq!(
        0xFF,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    check_eq_2!(2, backing_store.byte_length(), c"2 == backing_store->ByteLength()");
    let ab1_data = backing_store.data().cast::<u8>();
    let _cmp = cmp_eq_impl_i32(0xBB, *ab1_data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xBB == ab1_data[0]");
    let _cmp = cmp_eq_impl_i32(0xFF, *ab1_data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xFF == ab1_data[1]");
    *ab1_data.add(0).m() = 0xCC;
    *ab1_data.add(1).m() = 0x11;
    result = compile_run_str(c"u8_a[0] + u8_a[1]".p());
    check_eq!(
        0xDD,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_js_internal_to_external() {
    REGISTER_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL
        .p()
        .construct(Some(test_array_buffer_js_internal_to_external), c"ArrayBuffer_JSInternalToExternal".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_js_internal_to_external() {
    REGISTER_TEST_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p().construct(
        Some(test_array_buffer_js_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_JSInternalToExternal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_disable_detach() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 100, BackingStoreInitializationMode::ZeroInitialized);
    check!(ab.is_detachable(), c"ab->IsDetachable()");
    let buf = Utils::open_direct_handle_array_buffer(ab.deref());
    buf.set_is_detachable(false);
    check!(!ab.is_detachable(), c"!ab->IsDetachable()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DISABLE_DETACH: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_disable_detach() {
    REGISTER_ARRAY_BUFFER_DISABLE_DETACH
        .p()
        .construct(Some(test_array_buffer_disable_detach), c"ArrayBuffer_DisableDetach".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DISABLE_DETACH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_disable_detach() {
    REGISTER_TEST_ARRAY_BUFFER_DISABLE_DETACH.p().construct(
        Some(test_array_buffer_disable_detach),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_DisableDetach".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DISABLE_DETACH.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detaching_api() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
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
    let dv = DataView::make(Local::from_local_array_buffer(buffer), 1, 1023);
    check_internal_fields_are_zero::<_, { ArrayBufferView::INTERNAL_FIELD_COUNT }>(
        Local::<ArrayBufferView>::from_local_data_view(dv),
    );
    check_eq_2!(1, dv.byte_offset(), c"1 == dv->ByteOffset()");
    check_eq_2!(1023, dv.byte_length(), c"1023 == dv->ByteLength()");
    Ptr::to(&mut rt::scoped(externalize(buffer)).0);
    buffer.detach_with_key(Local::new()).check();
    check_eq_2!(0, buffer.byte_length(), c"0 == buffer->ByteLength()");
    check_is_detached(Local::from_local_uint8_array(u8a));
    check_is_detached(Local::from_local_uint8_clamped_array(u8c));
    check_is_detached(Local::from_local_int8_array(i8a));
    check_is_detached(Local::from_local_uint16_array(u16a));
    check_is_detached(Local::from_local_int16_array(i16a));
    check_is_detached(Local::from_local_uint32_array(u32a));
    check_is_detached(Local::from_local_int32_array(i32a));
    check_is_detached(Local::from_local_float32_array(f32a));
    check_is_detached(Local::from_local_float64_array(f64a));
    check_data_view_is_detached(dv);
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DETACHING_API: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_detaching_api() {
    REGISTER_ARRAY_BUFFER_DETACHING_API
        .p()
        .construct(Some(test_array_buffer_detaching_api), c"ArrayBuffer_DetachingApi".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACHING_API: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detaching_api() {
    REGISTER_TEST_ARRAY_BUFFER_DETACHING_API.p().construct(
        Some(test_array_buffer_detaching_api),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_DetachingApi".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACHING_API.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detaching_script() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"var ab = new ArrayBuffer(1024);var u8a = new Uint8Array(ab, 1, 1023);var u8c = new Uint8ClampedArray(ab, 1, 1023);var i8a = new Int8Array(ab, 1, 1023);var u16a = new Uint16Array(ab, 2, 511);var i16a = new Int16Array(ab, 2, 511);var u32a = new Uint32Array(ab, 4, 255);var i32a = new Int32Array(ab, 4, 255);var f32a = new Float32Array(ab, 4, 255);var f64a = new Float64Array(ab, 8, 127);var dv = new DataView(ab, 1, 1023);".p());
    let ab = compile_run_str(c"ab".p()).as_array_buffer();
    let dv = compile_run_str(c"dv".p()).as_data_view();
    Ptr::to(&mut rt::scoped(externalize(ab)).0);
    ab.detach_with_key(Local::new()).check();
    check_eq_2!(0, ab.byte_length(), c"0 == ab->ByteLength()");
    check_eq!(
        0,
        v8_run_int32value(v8_compile_str(c"ab.byteLength".p())),
        c"0 == v8_run_int32value(v8_compile(\"ab.byteLength\"))"
    );
    check_is_typed_array_var_detached(c"u8a".p());
    check_is_typed_array_var_detached(c"u8c".p());
    check_is_typed_array_var_detached(c"i8a".p());
    check_is_typed_array_var_detached(c"u16a".p());
    check_is_typed_array_var_detached(c"i16a".p());
    check_is_typed_array_var_detached(c"u32a".p());
    check_is_typed_array_var_detached(c"i32a".p());
    check_is_typed_array_var_detached(c"f32a".p());
    check_is_typed_array_var_detached(c"f64a".p());
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"dv.byteLength == 0 ".p());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
    {
        rt::object!(try_catch = TryCatch::construct(isolate));
        compile_run_str(c"dv.byteOffset == 0".p());
        check!(try_catch.has_caught(), c"try_catch.HasCaught()");
    }
    check_data_view_is_detached(dv);
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DETACHING_SCRIPT: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_detaching_script() {
    REGISTER_ARRAY_BUFFER_DETACHING_SCRIPT
        .p()
        .construct(Some(test_array_buffer_detaching_script), c"ArrayBuffer_DetachingScript".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACHING_SCRIPT: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detaching_script() {
    REGISTER_TEST_ARRAY_BUFFER_DETACHING_SCRIPT.p().construct(
        Some(test_array_buffer_detaching_script),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_DetachingScript".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACHING_SCRIPT.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_was_detached() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 0, BackingStoreInitializationMode::ZeroInitialized);
    check!(!ab.was_detached(), c"!ab->WasDetached()");
    ab.detach_with_key(Local::new()).check();
    check!(ab.was_detached(), c"ab->WasDetached()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_WAS_DETACHED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_was_detached() {
    REGISTER_ARRAY_BUFFER_WAS_DETACHED
        .p()
        .construct(Some(test_array_buffer_was_detached), c"ArrayBuffer_WasDetached".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_WAS_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_was_detached() {
    REGISTER_TEST_ARRAY_BUFFER_WAS_DETACHED.p().construct(
        Some(test_array_buffer_was_detached),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_WasDetached".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_WAS_DETACHED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_non_detachable_was_detached() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    compile_run_str(c"\n    var wasmMemory = new WebAssembly.Memory({initial: 1, maximum: 2});\n  ".p());
    let non_detachable = compile_run_str(c"wasmMemory.buffer".p()).as_array_buffer();
    check!(!non_detachable.is_detachable(), c"!non_detachable->IsDetachable()");
    check!(!non_detachable.was_detached(), c"!non_detachable->WasDetached()");
    compile_run_str(c"wasmMemory.grow(1)".p());
    check!(!non_detachable.is_detachable(), c"!non_detachable->IsDetachable()");
    check!(non_detachable.was_detached(), c"non_detachable->WasDetached()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_non_detachable_was_detached() {
    REGISTER_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED
        .p()
        .construct(Some(test_array_buffer_non_detachable_was_detached), c"ArrayBuffer_NonDetachableWasDetached".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_non_detachable_was_detached() {
    REGISTER_TEST_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED.p().construct(
        Some(test_array_buffer_non_detachable_was_detached),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_NonDetachableWasDetached".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NON_DETACHABLE_WAS_DETACHED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_externalize_empty() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 2, BackingStoreInitializationMode::ZeroInitialized);
    check_internal_fields_are_zero::<_, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    check_eq_2!(2, ab.byte_length(), c"2 == ab->ByteLength()");
    // Externalize the buffer (taking ownership of the backing store memory).
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize(ab));
    let u8a = Uint8Array::make(Local::from_local_array_buffer(ab), 0, 0);
    // Calling get_buffer() will materialize the ArrayBuffer (transitioning it from
    // on-heap to off-heap if need be). This should not affect whether it is
    // marked as is_external or not.
    use_2!(Use::new(Ptr::to(&mut u8a.get_buffer())));
    check_eq_2!(2, backing_store.byte_length(), c"2 == backing_store->ByteLength()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_EXTERNALIZE_EMPTY: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_externalize_empty() {
    REGISTER_ARRAY_BUFFER_EXTERNALIZE_EMPTY
        .p()
        .construct(Some(test_array_buffer_externalize_empty), c"ArrayBuffer_ExternalizeEmpty".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_EXTERNALIZE_EMPTY: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_externalize_empty() {
    REGISTER_TEST_ARRAY_BUFFER_EXTERNALIZE_EMPTY.p().construct(
        Some(test_array_buffer_externalize_empty),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_ExternalizeEmpty".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_EXTERNALIZE_EMPTY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_api_internal_to_external() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::make_usize(isolate, 1024, BackingStoreInitializationMode::ZeroInitialized);
    check_internal_fields_are_zero::<_, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab);
    check_eq_2!(1024, ab.byte_length(), c"1024 == ab->ByteLength()");
    invoke_major_gc(CcTest::heap());
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize_shared_array_buffer(ab));
    check_eq_2!(1024, backing_store.byte_length(), c"1024 == backing_store->ByteLength()");
    let data = backing_store.data().cast::<u8>();
    check_not_null!(data, c"(data) != nullptr");
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"ab".p())),
            Local::from_local_shared_array_buffer(ab)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"ab\"), ab).FromJust()"
    );
    let mut result = compile_run_str(c"ab.byteLength".p());
    check_eq!(
        1024,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8 = new Uint8Array(ab);u8[0] = 0xFF;u8[1] = 0xAA;u8.length".p());
    check_eq!(
        1024,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"1024 == result->Int32Value(env.local()).FromJust()"
    );
    let _cmp = cmp_eq_impl_i32(0xFF, *data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xFF == data[0]");
    let _cmp = cmp_eq_impl_i32(0xAA, *data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xAA == data[1]");
    *data.add(0).m() = 0xCC;
    *data.add(1).m() = 0x11;
    result = compile_run_str(c"u8[0] + u8[1]".p());
    check_eq!(
        0xDD,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_api_internal_to_external() {
    REGISTER_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p().construct(
        Some(test_shared_array_buffer_api_internal_to_external),
        c"SharedArrayBuffer_ApiInternalToExternal".p(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_api_internal_to_external() {
    REGISTER_TEST_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p().construct(
        Some(test_shared_array_buffer_api_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SharedArrayBuffer_ApiInternalToExternal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_API_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_js_internal_to_external() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let mut result = compile_run_str(
        c"var ab1 = new SharedArrayBuffer(2);var u8_a = new Uint8Array(ab1);u8_a[0] = 0xAA;u8_a[1] = 0xFF; u8_a.buffer"
            .p(),
    );
    let ab1 = result.as_shared_array_buffer();
    check_internal_fields_are_zero::<_, { ArrayBufferBase::INTERNAL_FIELD_COUNT }>(ab1);
    check_eq_2!(2, ab1.byte_length(), c"2 == ab1->ByteLength()");
    check!(!ab1.is_external(), c"!ab1->IsExternal()");
    rt::scoped!(shared_ptr<BackingStore>, backing_store = externalize_shared_array_buffer(ab1));
    result = compile_run_str(c"ab1.byteLength".p());
    check_eq!(
        2,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"2 == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[0]".p());
    check_eq!(
        0xAA,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xAA == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_a[1]".p());
    check_eq!(
        0xFF,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"var u8_b = new Uint8Array(ab1);u8_b[0] = 0xBB;u8_a[0]".p());
    check_eq!(
        0xBB,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xBB == result->Int32Value(env.local()).FromJust()"
    );
    result = compile_run_str(c"u8_b[1]".p());
    check_eq!(
        0xFF,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xFF == result->Int32Value(env.local()).FromJust()"
    );
    check_eq_2!(2, backing_store.byte_length(), c"2 == backing_store->ByteLength()");
    let ab1_data = backing_store.data().cast::<u8>();
    let _cmp = cmp_eq_impl_i32(0xBB, *ab1_data.add(0));
    rt::check!(_cmp, v8_fatal, c"0xBB == ab1_data[0]");
    let _cmp = cmp_eq_impl_i32(0xFF, *ab1_data.add(1));
    rt::check!(_cmp, v8_fatal, c"0xFF == ab1_data[1]");
    *ab1_data.add(0).m() = 0xCC;
    *ab1_data.add(1).m() = 0x11;
    result = compile_run_str(c"u8_a[0] + u8_a[1]".p());
    check_eq!(
        0xDD,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0xDD == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_js_internal_to_external() {
    REGISTER_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p().construct(
        Some(test_shared_array_buffer_js_internal_to_external),
        c"SharedArrayBuffer_JSInternalToExternal".p(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_js_internal_to_external() {
    REGISTER_TEST_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p().construct(
        Some(test_shared_array_buffer_js_internal_to_external),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SharedArrayBuffer_JSInternalToExternal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_JS_INTERNAL_TO_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_skip_array_buffer_backing_store_during_gc() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let buffer = CcTest::array_buffer_allocator().allocate(100);
    // Make sure the pointer looks like a heap object
    let address = buffer.raw() as usize | HEAP_OBJECT_TAG as usize;
    let store_ptr = Ptr::new(address as *mut rt::c_void);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(store_ptr, 8, Some(|_: *mut rt::c_void, _: usize, _: *mut rt::c_void| {}), Ptr::null()));
    // Create ArrayBuffer with pointer-that-cannot-be-visited in the backing store
    let ab = ArrayBuffer::make(isolate, shared_ptr::from_unique_ptr(backing_store.p()));
    // Should not crash
    empty_new_space_using_gc(CcTest::heap());
    invoke_major_gc(CcTest::heap());
    invoke_major_gc(CcTest::heap());
    // Should not move the pointer
    check_eq!(rt::scoped(ab.get_backing_store()).0.data(), store_ptr, c"ab->GetBackingStore()->Data() == store_ptr");
    check_eq!(ab.data(), store_ptr, c"ab->Data() == store_ptr");
    CcTest::array_buffer_allocator().free(buffer, 100);
}

#[cfg(feature = "cctest")]
pub static REGISTER_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_skip_array_buffer_backing_store_during_gc() {
    REGISTER_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC
        .p()
        .construct(Some(test_skip_array_buffer_backing_store_during_gc), c"SkipArrayBufferBackingStoreDuringGC".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_skip_array_buffer_backing_store_during_gc() {
    REGISTER_TEST_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC.p().construct(
        Some(test_skip_array_buffer_backing_store_during_gc),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SkipArrayBufferBackingStoreDuringGC".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SKIP_ARRAY_BUFFER_BACKING_STORE_DURING_GC.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_skip_array_buffer_during_scavenge() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Make sure the pointer looks like a heap object
    let tmp = Object::make(isolate);
    let store_ptr = Ptr::new(ValueHelper::value_as_address(tmp.deref()) as *mut u8);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(store_ptr.cast(), 8, Some(|_: *mut rt::c_void, _: usize, _: *mut rt::c_void| {}), Ptr::null()));
    invoke_minor_gc(CcTest::heap());
    // Create ArrayBuffer with pointer-that-cannot-be-visited in the backing store
    let ab = ArrayBuffer::make(isolate, shared_ptr::from_unique_ptr(backing_store.p()));
    // Should not crash,
    // i.e. backing store pointer should not be treated as a heap object pointer
    empty_new_space_using_gc(CcTest::heap());
    let _cmp = rt::scoped(ab.get_backing_store()).0.data() == store_ptr.cast();
    rt::check!(_cmp, v8_fatal, c"ab->GetBackingStore()->Data() == store_ptr");
    let _cmp = ab.data() == store_ptr.cast();
    rt::check!(_cmp, v8_fatal, c"ab->Data() == store_ptr");
}

#[cfg(feature = "cctest")]
pub static REGISTER_SKIP_ARRAY_BUFFER_DURING_SCAVENGE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_skip_array_buffer_during_scavenge() {
    REGISTER_SKIP_ARRAY_BUFFER_DURING_SCAVENGE
        .p()
        .construct(Some(test_skip_array_buffer_during_scavenge), c"SkipArrayBufferDuringScavenge".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SKIP_ARRAY_BUFFER_DURING_SCAVENGE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_skip_array_buffer_during_scavenge() {
    REGISTER_TEST_SKIP_ARRAY_BUFFER_DURING_SCAVENGE.p().construct(
        Some(test_skip_array_buffer_during_scavenge),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SkipArrayBufferDuringScavenge".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SKIP_ARRAY_BUFFER_DURING_SCAVENGE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_regress1006600() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = compile_run_checked(isolate, c"new ArrayBuffer()".p());
    for i in 0..ArrayBufferBase::EMBEDDER_FIELD_COUNT {
        check_null!(ab.as_().get_aligned_pointer_from_internal_field(i, EMBEDDER_DATA_TYPE_TAG_DEFAULT), c"(ab.As<v8::Object>()->GetAlignedPointerFromInternalField( i, v8::kEmbedderDataTypeTagDefault)) == nullptr");
    }
}

#[cfg(feature = "cctest")]
pub static REGISTER_REGRESS1006600: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_regress1006600() {
    REGISTER_REGRESS1006600.p().construct(Some(test_regress1006600), c"Regress1006600".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_REGRESS1006600: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_regress1006600() {
    REGISTER_TEST_REGRESS1006600.p().construct(
        Some(test_regress1006600),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"Regress1006600".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_REGRESS1006600.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        shared_ptr<BackingStore>,
        backing_store = shared_ptr::from_unique_ptr(Ptr::to(
            &mut rt::scoped(ArrayBuffer::new_backing_store(
                isolate,
                100,
                BackingStoreInitializationMode::ZeroInitialized,
                BackingStoreOnFailureMode::OutOfMemory
            ))
            .0
        ))
    );
    check!(!backing_store.is_shared(), c"!backing_store->IsShared()");
    check!(!backing_store.is_resizable_by_user_java_script(), c"!backing_store->IsResizableByUserJavaScript()");
    let ab = ArrayBuffer::make(isolate, shared_ptr::new_copy(backing_store));
    check_eq!(
        backing_store.get(),
        rt::scoped(ab.get_backing_store()).0.get(),
        c"backing_store.get() == ab->GetBackingStore().get()"
    );
    check_eq!(backing_store.data(), ab.data(), c"backing_store->Data() == ab->Data()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_backing_store() {
    REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE
        .p()
        .construct(Some(test_array_buffer_new_backing_store), c"ArrayBuffer_NewBackingStore".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store() {
    REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE.p().construct(
        Some(test_array_buffer_new_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_NewBackingStore".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_resizable_backing_store() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        shared_ptr<BackingStore>,
        backing_store =
            shared_ptr::from_unique_ptr(Ptr::to(&mut rt::scoped(ArrayBuffer::new_resizable_backing_store(32, 1024)).0))
    );
    check!(!backing_store.is_shared(), c"!backing_store->IsShared()");
    check!(backing_store.is_resizable_by_user_java_script(), c"backing_store->IsResizableByUserJavaScript()");
    check_eq_2!(1024, backing_store.max_byte_length(), c"1024 == backing_store->MaxByteLength()");
    let ab = ArrayBuffer::make(isolate, shared_ptr::new_copy(backing_store));
    check_eq!(
        backing_store.get(),
        rt::scoped(ab.get_backing_store()).0.get(),
        c"backing_store.get() == ab->GetBackingStore().get()"
    );
    check_eq!(backing_store.data(), ab.data(), c"backing_store->Data() == ab->Data()");
    check_eq!(
        backing_store.max_byte_length(),
        ab.max_byte_length(),
        c"backing_store->MaxByteLength() == ab->MaxByteLength()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_resizable_backing_store() {
    REGISTER_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE
        .p()
        .construct(Some(test_array_buffer_new_resizable_backing_store), c"ArrayBuffer_NewResizableBackingStore".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_resizable_backing_store() {
    REGISTER_TEST_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE.p().construct(
        Some(test_array_buffer_new_resizable_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_NewResizableBackingStore".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_RESIZABLE_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(
        shared_ptr<BackingStore>,
        backing_store = shared_ptr::from_unique_ptr(Ptr::to(
            &mut rt::scoped(SharedArrayBuffer::new_backing_store(
                isolate,
                100,
                BackingStoreInitializationMode::ZeroInitialized,
                BackingStoreOnFailureMode::OutOfMemory
            ))
            .0
        ))
    );
    check!(backing_store.is_shared(), c"backing_store->IsShared()");
    check!(!backing_store.is_resizable_by_user_java_script(), c"!backing_store->IsResizableByUserJavaScript()");
    let ab = SharedArrayBuffer::make(isolate, shared_ptr::new_copy(backing_store));
    check_eq!(
        backing_store.get(),
        rt::scoped(ab.get_backing_store()).0.get(),
        c"backing_store.get() == ab->GetBackingStore().get()"
    );
    check_eq!(backing_store.data(), ab.data(), c"backing_store->Data() == ab->Data()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_new_backing_store() {
    REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE
        .p()
        .construct(Some(test_shared_array_buffer_new_backing_store), c"SharedArrayBuffer_NewBackingStore".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store() {
    REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE.p().construct(
        Some(test_shared_array_buffer_new_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SharedArrayBuffer_NewBackingStore".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store_unreasonable() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = SharedArrayBuffer::new_backing_store(isolate, *UNREASONABLE_SIZE.p(), BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::ReturnNull));
    check!(!backing_store.to_bool(), c"!backing_store");
}

#[cfg(feature = "cctest")]
pub static REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_shared_array_buffer_new_backing_store_unreasonable() {
    REGISTER_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p().construct(
        Some(test_shared_array_buffer_new_backing_store_unreasonable),
        c"SharedArrayBuffer_NewBackingStore_Unreasonable".p(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store_unreasonable() {
    REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p().construct(
        Some(test_shared_array_buffer_new_backing_store_unreasonable),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SharedArrayBuffer_NewBackingStore_Unreasonable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store_unreasonable() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(isolate, *UNREASONABLE_SIZE.p(), BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::ReturnNull));
    check!(!backing_store.to_bool(), c"!backing_store");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<RegisterThreadedTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_backing_store_unreasonable() {
    REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p().construct(
        Some(test_array_buffer_new_backing_store_unreasonable),
        c"ArrayBuffer_NewBackingStore_Unreasonable".p(),
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_unreasonable() {
    REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p().construct(
        Some(test_array_buffer_new_backing_store_unreasonable),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_NewBackingStore_Unreasonable".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_UNREASONABLE.p());
}

pub static BACKING_STORE_CUSTOM_DATA: rt::Global<Ptr<rt::c_void>> = rt::Global::new(Ptr::null());

pub static BACKING_STORE_CUSTOM_LENGTH: rt::Global<usize> = rt::Global::new(0);

pub static BACKING_STORE_CUSTOM_CALLED: rt::Global<bool> = rt::Global::new(false);

pub const BACKING_STORE_CUSTOM_DELETER_DATA: isize = 1234567;

#[cfg(feature = "cctest")]
pub unsafe fn backing_store_custom_deleter(data: Ptr<rt::c_void>, length: usize, deleter_data: Ptr<rt::c_void>) {
    check!(!*BACKING_STORE_CUSTOM_CALLED.p(), c"!backing_store_custom_called");
    check_eq!(*BACKING_STORE_CUSTOM_DATA.p(), data, c"backing_store_custom_data == data");
    check_eq!(*BACKING_STORE_CUSTOM_LENGTH.p(), length, c"backing_store_custom_length == length");
    let _cmp = BACKING_STORE_CUSTOM_DELETER_DATA == deleter_data.raw() as usize as isize;
    rt::check!(_cmp, v8_fatal, c"backing_store_custom_deleter_data == reinterpret_cast<intptr_t>(deleter_data)");
    CcTest::array_buffer_allocator().free(data, length);
    *BACKING_STORE_CUSTOM_CALLED.p().m() = true;
}

#[cfg(feature = "cctest")]
pub unsafe fn backing_store_custom_deleter_plain(p0: *mut rt::c_void, p1: usize, p2: *mut rt::c_void) {
    backing_store_custom_deleter(Ptr::new(p0), p1, Ptr::new(p2))
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store_custom_deleter() {
    // Create and destroy a backing store.
    *BACKING_STORE_CUSTOM_CALLED.p().m() = false;
    *BACKING_STORE_CUSTOM_DATA.p().m() = CcTest::array_buffer_allocator().allocate(100);
    *BACKING_STORE_CUSTOM_LENGTH.p().m() = 100;
    Ptr::to(
        &mut rt::scoped(ArrayBuffer::new_backing_store_void(
            *BACKING_STORE_CUSTOM_DATA.p(),
            *BACKING_STORE_CUSTOM_LENGTH.p(),
            Some(backing_store_custom_deleter_plain),
            Ptr::new(BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void),
        ))
        .0,
    );
    check!(*BACKING_STORE_CUSTOM_CALLED.p(), c"backing_store_custom_called");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_custom_deleter() {
    REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p().construct(
        Some(test_array_buffer_new_backing_store_custom_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_NewBackingStore_CustomDeleter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store_custom_deleter() {
    // Create and destroy a backing store.
    *BACKING_STORE_CUSTOM_CALLED.p().m() = false;
    *BACKING_STORE_CUSTOM_DATA.p().m() = CcTest::array_buffer_allocator().allocate(100);
    *BACKING_STORE_CUSTOM_LENGTH.p().m() = 100;
    Ptr::to(
        &mut rt::scoped(SharedArrayBuffer::new_backing_store_void(
            *BACKING_STORE_CUSTOM_DATA.p(),
            *BACKING_STORE_CUSTOM_LENGTH.p(),
            Some(backing_store_custom_deleter_plain),
            Ptr::new(BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void),
        ))
        .0,
    );
    check!(*BACKING_STORE_CUSTOM_CALLED.p(), c"backing_store_custom_called");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store_custom_deleter() {
    REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p().construct(
        Some(test_shared_array_buffer_new_backing_store_custom_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SharedArrayBuffer_NewBackingStore_CustomDeleter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_CUSTOM_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_new_backing_store_empty_deleter() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let size: usize = 100;
    let buffer = CcTest::array_buffer_allocator().allocate(size);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(buffer, size, Some(BackingStore::empty_deleter_plain), Ptr::null()));
    let external_memory_before =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    ArrayBuffer::make(isolate, shared_ptr::from_unique_ptr(backing_store.p()));
    let external_memory_after =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    // The ArrayBuffer constructor does not increase the external memory counter.
    // The counter may decrease however if the allocation triggers GC.
    check_ge!(external_memory_before, external_memory_after, c"external_memory_before >= external_memory_after");
    CcTest::array_buffer_allocator().free(buffer, size);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_empty_deleter() {
    REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p().construct(
        Some(test_array_buffer_new_backing_store_empty_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_NewBackingStore_EmptyDeleter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_new_backing_store_empty_deleter() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let size: usize = 100;
    let buffer = CcTest::array_buffer_allocator().allocate(size);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = SharedArrayBuffer::new_backing_store_void(buffer, size, Some(BackingStore::empty_deleter_plain), Ptr::null()));
    let external_memory_before =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    SharedArrayBuffer::make(isolate, shared_ptr::from_unique_ptr(backing_store.p()));
    let external_memory_after =
        ExternalMemoryAccounter::get_total_amount_of_external_allocated_memory_for_testing(isolate) as usize;
    // The SharedArrayBuffer constructor does not increase the external memory
    // counter. The counter may decrease however if the allocation triggers GC.
    check_ge!(external_memory_before, external_memory_after, c"external_memory_before >= external_memory_after");
    CcTest::array_buffer_allocator().free(buffer, size);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_new_backing_store_empty_deleter() {
    REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p().construct(
        Some(test_shared_array_buffer_new_backing_store_empty_deleter),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SharedArrayBuffer_NewBackingStore_EmptyDeleter".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_NEW_BACKING_STORE_EMPTY_DELETER.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_not_shared() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
    check!(!rt::scoped(ab.get_backing_store()).0.is_shared(), c"!ab->GetBackingStore()->IsShared()");
    check!(
        !rt::scoped(ArrayBuffer::new_backing_store(
            isolate,
            8,
            BackingStoreInitializationMode::ZeroInitialized,
            BackingStoreOnFailureMode::OutOfMemory
        ))
        .0
        .is_shared(),
        c"!v8::ArrayBuffer::NewBackingStore(isolate, 8)->IsShared()"
    );
    *BACKING_STORE_CUSTOM_CALLED.p().m() = false;
    *BACKING_STORE_CUSTOM_DATA.p().m() = CcTest::array_buffer_allocator().allocate(100);
    *BACKING_STORE_CUSTOM_LENGTH.p().m() = 100;
    check!(!rt::scoped(ArrayBuffer::new_backing_store_void(*BACKING_STORE_CUSTOM_DATA.p(), *BACKING_STORE_CUSTOM_LENGTH.p(), Some(backing_store_custom_deleter_plain), Ptr::new(BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void))).0.is_shared(), c"!v8::ArrayBuffer::NewBackingStore( backing_store_custom_data, backing_store_custom_length, BackingStoreCustomDeleter, reinterpret_cast<void*>(backing_store_custom_deleter_data)) ->IsShared()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_BACKING_STORE_NOT_SHARED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_backing_store_not_shared() {
    REGISTER_BACKING_STORE_NOT_SHARED.p().construct(Some(test_backing_store_not_shared), c"BackingStore_NotShared".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_NOT_SHARED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_not_shared() {
    REGISTER_TEST_BACKING_STORE_NOT_SHARED.p().construct(
        Some(test_backing_store_not_shared),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"BackingStore_NotShared".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_NOT_SHARED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_shared() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = SharedArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
    check!(rt::scoped(ab.get_backing_store()).0.is_shared(), c"ab->GetBackingStore()->IsShared()");
    check!(
        rt::scoped(SharedArrayBuffer::new_backing_store(
            isolate,
            8,
            BackingStoreInitializationMode::ZeroInitialized,
            BackingStoreOnFailureMode::OutOfMemory
        ))
        .0
        .is_shared(),
        c"v8::SharedArrayBuffer::NewBackingStore(isolate, 8)->IsShared()"
    );
    *BACKING_STORE_CUSTOM_CALLED.p().m() = false;
    *BACKING_STORE_CUSTOM_DATA.p().m() = CcTest::array_buffer_allocator().allocate(100);
    *BACKING_STORE_CUSTOM_LENGTH.p().m() = 100;
    check!(rt::scoped(SharedArrayBuffer::new_backing_store_void(*BACKING_STORE_CUSTOM_DATA.p(), *BACKING_STORE_CUSTOM_LENGTH.p(), Some(backing_store_custom_deleter_plain), Ptr::new(BACKING_STORE_CUSTOM_DELETER_DATA as usize as *mut rt::c_void))).0.is_shared(), c"v8::SharedArrayBuffer::NewBackingStore( backing_store_custom_data, backing_store_custom_length, BackingStoreCustomDeleter, reinterpret_cast<void*>(backing_store_custom_deleter_data)) ->IsShared()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_BACKING_STORE_SHARED: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_backing_store_shared() {
    REGISTER_BACKING_STORE_SHARED.p().construct(Some(test_backing_store_shared), c"BackingStore_Shared".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_SHARED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_shared() {
    REGISTER_TEST_BACKING_STORE_SHARED.p().construct(
        Some(test_backing_store_shared),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"BackingStore_Shared".p(),
        true,
        true,
        Ptr::null(),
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
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(Ptr::null(), 0, Some(BackingStore::empty_deleter_plain), Ptr::null()));
    let buffer = ArrayBuffer::make(isolate, shared_ptr::from_unique_ptr(backing_store.p()));
    check!(
        Ptr::to(&mut env.arrow().global().set(
            env.local(),
            Local::from_local(v8_str(c"buffer".p())),
            Local::from_local_array_buffer(buffer)
        ))
        .from_just_move(),
        c"env->Global()->Set(env.local(), v8_str(\"buffer\"), buffer).FromJust()"
    );
    let result = compile_run_checked(isolate, c"const view = new Int32Array(buffer);view[0] = 14;view[0];".p());
    check_eq!(
        0,
        Ptr::to(&mut result.int32_value(env.local())).from_just_move(),
        c"0 == result->Int32Value(env.local()).FromJust()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_new_backing_store_null_data() {
    REGISTER_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA
        .p()
        .construct(Some(test_array_buffer_new_backing_store_null_data), c"ArrayBuffer_NewBackingStore_NullData".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_new_backing_store_null_data() {
    REGISTER_TEST_ARRAY_BUFFER_NEW_BACKING_STORE_NULL_DATA.p().construct(
        Some(test_array_buffer_new_backing_store_null_data),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_NewBackingStore_NullData".p(),
        true,
        true,
        Ptr::null(),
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

rt::derives!(DummyAllocator, base: ArrayBufferAllocator);

impl DummyAllocator {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self {
            base: ArrayBufferAllocator::new(),
            allocator: unique_ptr::with_ptr(ArrayBufferAllocator::new_default_allocator()),
            allocation_count: 0,
        };
        this.vptr = Ptr::new(rt::table!(DUMMY_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        check_eq_3!(self.allocation_count(), 0, c"allocation_count() == 0");
        self.allocator.destroy::<(), (), (), ()>();
        ArrayBufferAllocator::destroy(self);
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        self.m().allocation_count = self.allocation_count.wrapping_add(1);
        self.allocator.allocate(length)
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        self.m().allocation_count = self.allocation_count.wrapping_add(1);
        self.allocator.allocate_uninitialized(length)
    }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        self.m().allocation_count = self.allocation_count.wrapping_sub(1);
        self.allocator.free(data, length);
    }

    #[inline]
    pub unsafe fn allocation_count(&self) -> usize { self.allocation_count }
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
    type_info: ptr::null(),
    slots: DummyAllocatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
        allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
        free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
        max_allocation_size: |p0| unsafe { Ptr::new(p0 as *mut ArrayBufferAllocator).max_allocation_size() },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
            p_.raw()
        },
    },
},));

#[cfg(feature = "cctest")]
rt::forward!(DummyAllocator as v8_maybe::New: new() -> Self = Self::new);

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_hold_allocator_alive_until_isolate_shutdown() {
    rt::scoped!(shared_ptr<DummyAllocator>, allocator = make_shared::<DummyAllocator>());
    rt::scoped!(weak_ptr<DummyAllocator>, allocator_weak = weak_ptr::from_shared_ptr(allocator));
    rt::object!(create_params = CreateParams::construct());
    create_params.array_buffer_allocator_shared.assign_shared_ptr_copy(allocator);
    let isolate = Isolate::make(create_params);
    isolate.enter();
    allocator.reset();
    create_params.array_buffer_allocator_shared.reset();
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    check_eq_3!(
        rt::scoped(allocator_weak.lock()).0.allocation_count(),
        0,
        c"allocator_weak.lock()->allocation_count() == 0"
    );
    {
        // Create an ArrayBuffer and do not garbage collect it. This should make
        // the allocator be released automatically once the Isolate is disposed.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null())
            ))
        );
        ArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
        // This should be inside the HandleScope, so that we can be sure that
        // the allocation is not garbage collected yet.
        check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
        check_eq_3!(
            rt::scoped(allocator_weak.lock()).0.allocation_count(),
            1,
            c"allocator_weak.lock()->allocation_count() == 1"
        );
    }
    isolate.exit();
    isolate.dispose();
    check!(allocator_weak.expired(), c"allocator_weak.expired()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_UNTIL_ISOLATE_SHUTDOWN: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_hold_allocator_alive_until_isolate_shutdown() {
    REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_UNTIL_ISOLATE_SHUTDOWN.p().construct(
        Some(test_backing_store_hold_allocator_alive_until_isolate_shutdown),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"BackingStore_HoldAllocatorAlive_UntilIsolateShutdown".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_UNTIL_ISOLATE_SHUTDOWN.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_hold_allocator_alive_after_isolate_shutdown() {
    rt::scoped!(shared_ptr<DummyAllocator>, allocator = make_shared::<DummyAllocator>());
    rt::scoped!(weak_ptr<DummyAllocator>, allocator_weak = weak_ptr::from_shared_ptr(allocator));
    rt::object!(create_params = CreateParams::construct());
    create_params.array_buffer_allocator_shared.assign_shared_ptr_copy(allocator);
    let isolate = Isolate::make(create_params);
    isolate.enter();
    allocator.reset();
    create_params.array_buffer_allocator_shared.reset();
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    check_eq_3!(
        rt::scoped(allocator_weak.lock()).0.allocation_count(),
        0,
        c"allocator_weak.lock()->allocation_count() == 0"
    );
    rt::scoped!(shared_ptr<BackingStore>, backing_store = <shared_ptr<BackingStore>>::new());
    {
        // Create an ArrayBuffer and do not garbage collect it. This should make
        // the allocator be released automatically once the Isolate is disposed.
        let _handle_scope = rt::scoped(HandleScope::new(isolate));
        rt::object!(
            context_scope = ContextScope::construct(Context::make(
                isolate,
                Ptr::null(),
                MaybeLocal::new(),
                MaybeLocal::new(),
                DeserializeInternalFieldsCallback::new(None, Ptr::null()),
                Ptr::null(),
                DeserializeContextDataCallback::new(None, Ptr::null()),
                DeserializeAPIWrapperCallback::new(None, Ptr::null())
            ))
        );
        let ab = ArrayBuffer::make_usize(isolate, 8, BackingStoreInitializationMode::ZeroInitialized);
        backing_store.assign_move(Ptr::to(&mut rt::scoped(ab.get_backing_store()).0));
    }
    isolate.exit();
    isolate.dispose();
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    check_eq_3!(
        rt::scoped(allocator_weak.lock()).0.allocation_count(),
        1,
        c"allocator_weak.lock()->allocation_count() == 1"
    );
    backing_store.reset();
    check!(allocator_weak.expired(), c"allocator_weak.expired()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_AFTER_ISOLATE_SHUTDOWN: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_hold_allocator_alive_after_isolate_shutdown() {
    REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_AFTER_ISOLATE_SHUTDOWN.p().construct(
        Some(test_backing_store_hold_allocator_alive_after_isolate_shutdown),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"BackingStore_HoldAllocatorAlive_AfterIsolateShutdown".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_HOLD_ALLOCATOR_ALIVE_AFTER_ISOLATE_SHUTDOWN.p());
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullptrAllocator {
    pub base: ArrayBufferAllocator,
}

rt::derives!(NullptrAllocator, base: ArrayBufferAllocator);

impl NullptrAllocator {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ArrayBufferAllocator::new() };
        this.vptr = Ptr::new(rt::table!(NULLPTR_ALLOCATOR_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { ArrayBufferAllocator::destroy(self); }
}

rt::forward!(NullptrAllocator as v8_maybe::New: new() -> Self = Self::new);

impl NullptrAllocator {
    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        check_eq_3!(length, 0, c"length == 0");
        Ptr::null()
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        check_eq_3!(length, 0, c"length == 0");
        Ptr::null()
    }

    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        let _cmp = data.is_null();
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
    type_info: ptr::null(),
    slots: NullptrAllocatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        allocate: |p0, p1| unsafe { (*p0).allocate(p1).raw() },
        allocate_uninitialized: |p0, p1| unsafe { (*p0).allocate_uninitialized(p1).raw() },
        free: |p0, p1, p2| unsafe { (*p0).free(Ptr::new(p1), p2) },
        max_allocation_size: |p0| unsafe { Ptr::new(p0 as *mut ArrayBufferAllocator).max_allocation_size() },
        get_page_allocator: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
            p_.raw()
        },
    },
},));

#[cfg(feature = "cctest")]
pub unsafe fn test_backing_store_release_allocator_nullptr_backing_store() {
    rt::scoped!(shared_ptr<NullptrAllocator>, allocator = make_shared::<NullptrAllocator>());
    rt::scoped!(weak_ptr<NullptrAllocator>, allocator_weak = weak_ptr::from_shared_ptr(allocator));
    rt::object!(create_params = CreateParams::construct());
    create_params.array_buffer_allocator_shared.assign_shared_ptr_copy(allocator);
    let isolate = Isolate::make(create_params);
    isolate.enter();
    allocator.reset();
    create_params.array_buffer_allocator_shared.reset();
    check!(!allocator_weak.expired(), c"!allocator_weak.expired()");
    {
        rt::scoped!(
            shared_ptr<BackingStore>,
            backing_store = shared_ptr::from_unique_ptr(Ptr::to(
                &mut rt::scoped(ArrayBuffer::new_backing_store(
                    isolate,
                    0,
                    BackingStoreInitializationMode::ZeroInitialized,
                    BackingStoreOnFailureMode::OutOfMemory
                ))
                .0
            ))
        );
        // This should release a reference to the allocator, even though the
        // buffer is empty/nullptr.
        backing_store.reset();
    }
    isolate.exit();
    isolate.dispose();
    check!(allocator_weak.expired(), c"allocator_weak.expired()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_BACKING_STORE_RELEASE_ALLOCATOR_NULLPTR_BACKING_STORE: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_backing_store_release_allocator_nullptr_backing_store() {
    REGISTER_TEST_BACKING_STORE_RELEASE_ALLOCATOR_NULLPTR_BACKING_STORE.p().construct(
        Some(test_backing_store_release_allocator_nullptr_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"BackingStore_ReleaseAllocator_NullptrBackingStore".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_BACKING_STORE_RELEASE_ALLOCATOR_NULLPTR_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_resizable() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let rab = compile_run_str(RAB_SOURCE.p().cast()).as_array_buffer();
    check!(
        rt::scoped(rab.get_backing_store()).0.is_resizable_by_user_java_script(),
        c"rab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    check_eq_2!(32, rab.byte_length(), c"32 == rab->ByteLength()");
    check_eq_2!(1024, rab.max_byte_length(), c"1024 == rab->MaxByteLength()");
    let gsab = compile_run_str(GSAB_SOURCE.p().cast()).as_shared_array_buffer();
    check!(
        rt::scoped(gsab.get_backing_store()).0.is_resizable_by_user_java_script(),
        c"gsab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    check_eq_2!(32, gsab.byte_length(), c"32 == gsab->ByteLength()");
    check_eq_2!(1024, gsab.max_byte_length(), c"1024 == gsab->MaxByteLength()");
    check_eq!(
        gsab.max_byte_length(),
        rt::scoped(gsab.get_backing_store()).0.max_byte_length(),
        c"gsab->MaxByteLength() == gsab->GetBackingStore()->MaxByteLength()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_RESIZABLE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_resizable() {
    REGISTER_TEST_ARRAY_BUFFER_RESIZABLE.p().construct(
        Some(test_array_buffer_resizable),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_Resizable".p(),
        true,
        true,
        Ptr::null(),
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
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    // Fixed-length ArrayBuffers' byte length are equal to their max byte length.
    let ab = compile_run_str(c"new ArrayBuffer(32);".p()).as_array_buffer();
    check!(
        !rt::scoped(ab.get_backing_store()).0.is_resizable_by_user_java_script(),
        c"!ab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    check_eq_2!(32, ab.byte_length(), c"32 == ab->ByteLength()");
    check_eq_2!(32, ab.max_byte_length(), c"32 == ab->MaxByteLength()");
    check_eq!(
        ab.max_byte_length(),
        rt::scoped(ab.get_backing_store()).0.max_byte_length(),
        c"ab->MaxByteLength() == ab->GetBackingStore()->MaxByteLength()"
    );
    let sab = compile_run_str(c"new SharedArrayBuffer(32);".p()).as_shared_array_buffer();
    check!(
        !rt::scoped(sab.get_backing_store()).0.is_resizable_by_user_java_script(),
        c"!sab->GetBackingStore()->IsResizableByUserJavaScript()"
    );
    check_eq_2!(32, sab.byte_length(), c"32 == sab->ByteLength()");
    check_eq_2!(32, sab.max_byte_length(), c"32 == sab->MaxByteLength()");
    check_eq!(
        sab.max_byte_length(),
        rt::scoped(sab.get_backing_store()).0.max_byte_length(),
        c"sab->MaxByteLength() == sab->GetBackingStore()->MaxByteLength()"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_FIXED_LENGTH: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_fixed_length() {
    REGISTER_TEST_ARRAY_BUFFER_FIXED_LENGTH.p().construct(
        Some(test_array_buffer_fixed_length),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_FixedLength".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_FIXED_LENGTH.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_data_api_with_empty_external() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let ab = ArrayBuffer::make_usize(isolate, 0, BackingStoreInitializationMode::ZeroInitialized);
    let empty_buffer_ptr = empty_backing_store_buffer();
    check_eq!(empty_buffer_ptr, ab.data(), c"empty_buffer_ptr == ab->Data()");
    check_eq_2!(0, ab.byte_length(), c"0 == ab->ByteLength()");
    check_eq!(
        empty_buffer_ptr,
        rt::scoped(ab.get_backing_store()).0.data(),
        c"empty_buffer_ptr == ab->GetBackingStore()->Data()"
    );
    // Repeat test to make sure that accessing the backing store buffer hasn't
    // changed what the AB's Data method returns.
    check_eq!(empty_buffer_ptr, ab.data(), c"empty_buffer_ptr == ab->Data()");
    check_eq_2!(0, ab.byte_length(), c"0 == ab->ByteLength()");
    let buffer = CcTest::array_buffer_allocator().allocate(1);
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store_void(buffer, 0, Some(BackingStore::empty_deleter_plain), Ptr::null()));
    let ab2 = ArrayBuffer::make(isolate, shared_ptr::from_unique_ptr(backing_store.p()));
    check_eq!(buffer, ab2.data(), c"buffer == ab2->Data()");
    check_eq_2!(0, ab.byte_length(), c"0 == ab->ByteLength()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL: rt::Global<RegisterThreadedTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_array_buffer_data_api_with_empty_external() {
    REGISTER_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL
        .p()
        .construct(Some(test_array_buffer_data_api_with_empty_external), c"ArrayBuffer_DataApiWithEmptyExternal".p());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_data_api_with_empty_external() {
    REGISTER_TEST_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL.p().construct(
        Some(test_array_buffer_data_api_with_empty_external),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_DataApiWithEmptyExternal".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DATA_API_WITH_EMPTY_EXTERNAL.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_content(source: Ptr<i8>, expected: Ptr<rt::c_void>) {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _handle_scope = rt::scoped(HandleScope::new(isolate));
    let view = Local::<ArrayBufferView>::cast(compile_run_str(source));
    rt::local!(buffer, [u8; JSTypedArray::MAX_SIZE_IN_HEAP]);
    let mut storage = span::from_arr(buffer);
    storage = view.get_contents(storage);
    check_eq!(view.byte_length(), storage.size(), c"view->ByteLength() == storage.size()");
    if !expected.is_null() {
        check_eq!(
            0,
            rt::memcmp(storage.data().cast::<rt::c_void>(), expected, view.byte_length()),
            c"0 == memcmp(storage.data(), expected, view->ByteLength())"
        );
    } else {
        check_eq_2!(0, storage.size(), c"0 == storage.size()");
    }
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_uint8() {
    let source = c"new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8, 9])".p();
    let mut expected: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT8: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_uint8() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT8.p().construct(
        Some(test_array_buffer_view_get_contents_small_uint8),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsSmallUint8".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT8.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_uint8() {
    let source = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}array".p();
    rt::local!(expected, [u8; 100]);
    for i in 0..100u8 {
        *expected.cast::<u8>().offset(i as isize).m() = i;
    }
    test_array_buffer_view_get_content(source, expected.cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT8: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_uint8() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT8.p().construct(
        Some(test_array_buffer_view_get_contents_large_uint8),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsLargeUint8".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT8.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_uint8_view() {
    let source = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new Uint8Array(array.buffer, 70, 9)".p();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT8_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_uint8_view() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT8_VIEW.p().construct(
        Some(test_array_buffer_view_get_contents_uint8_view),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsUint8View".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT8_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_uint32() {
    let source = c"new Uint16Array([1, 2, 3, 4, 5, 6, 7, 8, 9])".p();
    let mut expected: [u16; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT32: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_uint32() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT32.p().construct(
        Some(test_array_buffer_view_get_contents_small_uint32),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsSmallUint32".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_UINT32.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_uint16() {
    let source = c"let array = new Uint16Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}array".p();
    rt::local!(expected, [u16; 100]);
    for i in 0..100u16 {
        *expected.cast::<u16>().offset(i as isize).m() = i;
    }
    test_array_buffer_view_get_content(source, expected.cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT16: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_uint16() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT16.p().construct(
        Some(test_array_buffer_view_get_contents_large_uint16),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsLargeUint16".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_UINT16.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_uint16_view() {
    let source = c"let array = new Uint16Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new Uint16Array(array.buffer, 140, 9)".p();
    let mut expected: [u16; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT16_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_uint16_view() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT16_VIEW.p().construct(
        Some(test_array_buffer_view_get_contents_uint16_view),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsUint16View".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_UINT16_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_data_view() {
    let source = c"let array = new Uint8Array([1, 2, 3, 4, 5, 6, 7, 8, 9]);new DataView(array.buffer)".p();
    let mut expected: [u8; 9] = [1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_data_view() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_DATA_VIEW.p().construct(
        Some(test_array_buffer_view_get_contents_small_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsSmallDataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_data_view() {
    let source =
        c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(array.buffer)"
            .p();
    rt::local!(expected, [u8; 100]);
    for i in 0..100u8 {
        *expected.cast::<u8>().offset(i as isize).m() = i;
    }
    test_array_buffer_view_get_content(source, expected.cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_DATA_VIEW: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_data_view() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_DATA_VIEW.p().construct(
        Some(test_array_buffer_view_get_contents_large_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsLargeDataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_data_view_with_offset() {
    let source = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(array.buffer, 70, 9)".p();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DATA_VIEW_WITH_OFFSET: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_data_view_with_offset() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DATA_VIEW_WITH_OFFSET.p().construct(
        Some(test_array_buffer_view_get_contents_data_view_with_offset),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsDataViewWithOffset".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DATA_VIEW_WITH_OFFSET.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_small_resizable_data_view() {
    let source = c"let rsab = new ArrayBuffer(10, {maxByteLength: 20});let array = new Uint8Array(rsab);for (let i = 0; i < 10; ++i) {  array[i] = i;}new DataView(rsab)".p();
    let mut expected: [u8; 10] = [0, 1, 2, 3, 4, 5, 6, 7, 8, 9];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_RESIZABLE_DATA_VIEW: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_small_resizable_data_view() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_RESIZABLE_DATA_VIEW.p().construct(
        Some(test_array_buffer_view_get_contents_small_resizable_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsSmallResizableDataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_SMALL_RESIZABLE_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_resizable_typed_array() {
    let source = c"let rsab = new ArrayBuffer(8, {maxByteLength: 8});let array = new Uint8Array(rsab);for (let i = 0; i < 8; ++i) {  array[i] = i;};array".p();
    let mut expected: [u8; 8] = [0, 1, 2, 3, 4, 5, 6, 7];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_TYPED_ARRAY: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_resizable_typed_array() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_TYPED_ARRAY.p().construct(
        Some(test_array_buffer_view_get_contents_resizable_typed_array),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsResizableTypedArray".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_TYPED_ARRAY.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_large_resizable_data_view() {
    let source = c"let rsab = new ArrayBuffer(100, {maxByteLength: 200});let array = new Uint8Array(rsab);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(rsab)".p();
    rt::local!(expected, [u8; 100]);
    for i in 0..100u8 {
        *expected.cast::<u8>().offset(i as isize).m() = i;
    }
    test_array_buffer_view_get_content(source, expected.cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_RESIZABLE_DATA_VIEW: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_large_resizable_data_view() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_RESIZABLE_DATA_VIEW.p().construct(
        Some(test_array_buffer_view_get_contents_large_resizable_data_view),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsLargeResizableDataView".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_LARGE_RESIZABLE_DATA_VIEW.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_resizable_data_view_with_offset() {
    let source = c"let rsab = new ArrayBuffer(100, {maxByteLength: 200});let array = new Uint8Array(rsab);for (let i = 0; i < 100; ++i) {  array[i] = i;}new DataView(rsab, 70, 9)".p();
    let mut expected: [u8; 10] = [70, 71, 72, 73, 74, 75, 76, 77, 78, 79];
    test_array_buffer_view_get_content(source, expected.p().cast());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_DATA_VIEW_WITH_OFFSET: rt::Global<CcTest> =
    rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_resizable_data_view_with_offset() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_DATA_VIEW_WITH_OFFSET.p().construct(
        Some(test_array_buffer_view_get_contents_resizable_data_view_with_offset),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsResizableDataViewWithOffset".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_RESIZABLE_DATA_VIEW_WITH_OFFSET.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_detached() {
    let source = c"let array = new Uint8Array(100);for (let i = 0; i < 100; ++i) {  array[i] = i;}const data_view = new DataView(array.buffer);let buffer = array.buffer.transfer();data_view".p();
    test_array_buffer_view_get_content(source, Ptr::null());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DETACHED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_detached() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DETACHED.p().construct(
        Some(test_array_buffer_view_get_contents_detached),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsDetached".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_DETACHED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_view_get_contents_out_of_bounds() {
    let source =
        c"let ab = new ArrayBuffer(100, {maxByteLength: 200}); let ta = new Uint8Array(ab, 2); ab.resize(1); ta".p();
    test_array_buffer_view_get_content(source, Ptr::null());
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_OUT_OF_BOUNDS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_view_get_contents_out_of_bounds() {
    REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_OUT_OF_BOUNDS.p().construct(
        Some(test_array_buffer_view_get_contents_out_of_bounds),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferView_GetContentsOutOfBounds".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_VIEW_GET_CONTENTS_OUT_OF_BOUNDS.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_immutable_backing_store() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(isolate, 100, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::OutOfMemory));
    check_5!(backing_store, c"backing_store");
    let i_backing_store = backing_store.get().cast::<backing_store::BackingStore>();
    i_backing_store.set_is_immutable(true);
    rt::check!(*i_backing_store.is_immutable().to_ref(), v8_fatal, c"i_backing_store->is_immutable()");
    rt::scoped!(shared_ptr<BackingStore>, shared_backing_store = shared_ptr::from_unique_ptr(backing_store.p()));
    let ab = ArrayBuffer::make(isolate, shared_ptr::new_copy(shared_backing_store));
    check!(ab.is_immutable(), c"ab->IsImmutable()");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_IMMUTABLE_BACKING_STORE: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_immutable_backing_store() {
    REGISTER_TEST_ARRAY_BUFFER_IMMUTABLE_BACKING_STORE.p().construct(
        Some(test_array_buffer_immutable_backing_store),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_ImmutableBackingStore".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_IMMUTABLE_BACKING_STORE.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_copy_array_buffer_bytes() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab1 = ArrayBuffer::make_usize(isolate, 6, BackingStoreInitializationMode::ZeroInitialized);
    let ab2 = ArrayBuffer::make_usize(isolate, 4, BackingStoreInitializationMode::ZeroInitialized);
    rt::memcpy_inline(ab1.data(), c"123456".p().cast::<rt::c_void>(), 6usize);
    rt::memcpy_inline(ab2.data(), c"ABCD".p().cast::<rt::c_void>(), 4usize);
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(0, 0, Local::from_local_array_buffer(ab2), 0),
        c"0 == ab1->CopyArrayBufferBytes(0, 0, ab2, 0)"
    );
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(6, 0, Local::from_local_array_buffer(ab2), 6),
        c"0 == ab1->CopyArrayBufferBytes(6, 0, ab2, 6)"
    );
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(0, 4, Local::from_local_array_buffer(ab2), 6),
        c"0 == ab1->CopyArrayBufferBytes(0, 4, ab2, 6)"
    );
    check_eq!(
        0,
        rt::memcmp(ab2.data(), c"ABCD".p().cast::<rt::c_void>(), 4usize),
        c"0 == std::memcmp(ab2->Data(), \"ABCD\", 4)"
    );
    check_eq_2!(
        4,
        ab1.copy_array_buffer_bytes(0, 6, Local::from_local_array_buffer(ab2), 0),
        c"4 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)"
    );
    check_eq!(
        0,
        rt::memcmp(ab2.data(), c"1234".p().cast::<rt::c_void>(), 4usize),
        c"0 == std::memcmp(ab2->Data(), \"1234\", 4)"
    );
    check_eq_2!(
        2,
        ab1.copy_array_buffer_bytes(0, 6, Local::from_local_array_buffer(ab2), 2),
        c"2 == ab1->CopyArrayBufferBytes(0, 6, ab2, 2)"
    );
    check_eq!(
        0,
        rt::memcmp(ab2.data(), c"1212".p().cast::<rt::c_void>(), 4usize),
        c"0 == std::memcmp(ab2->Data(), \"1212\", 4)"
    );
    ab2.detach_with_key(Local::new()).check();
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(0, 6, Local::from_local_array_buffer(ab2), 0),
        c"0 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)"
    );
    rt::scoped!(unique_ptr<BackingStore, default_delete<BackingStore>>, backing_store = ArrayBuffer::new_backing_store(isolate, 6, BackingStoreInitializationMode::ZeroInitialized, BackingStoreOnFailureMode::OutOfMemory));
    check_5!(backing_store, c"backing_store");
    let i_backing_store = backing_store.get().cast::<backing_store::BackingStore>();
    i_backing_store.set_is_immutable(true);
    rt::check!(*i_backing_store.is_immutable().to_ref(), v8_fatal, c"i_backing_store->is_immutable()");
    rt::scoped!(shared_ptr<BackingStore>, shared_backing_store = shared_ptr::from_unique_ptr(backing_store.p()));
    let ab3 = ArrayBuffer::make(isolate, shared_ptr::new_copy(shared_backing_store));
    check!(ab3.is_immutable(), c"ab3->IsImmutable()");
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(0, 6, Local::from_local_array_buffer(ab3), 0),
        c"0 == ab1->CopyArrayBufferBytes(0, 6, ab3, 0)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_copy_array_buffer_bytes() {
    REGISTER_TEST_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p().construct(
        Some(test_array_buffer_copy_array_buffer_bytes),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_CopyArrayBufferBytes".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_shared_array_buffer_copy_array_buffer_bytes() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    let ab1 = SharedArrayBuffer::make_usize(isolate, 6, BackingStoreInitializationMode::ZeroInitialized);
    let ab2 = SharedArrayBuffer::make_usize(isolate, 4, BackingStoreInitializationMode::ZeroInitialized);
    rt::memcpy_inline(ab1.data(), c"123456".p().cast::<rt::c_void>(), 6usize);
    rt::memcpy_inline(ab2.data(), c"ABCD".p().cast::<rt::c_void>(), 4usize);
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(0, 0, Local::from_local_shared_array_buffer(ab2), 0),
        c"0 == ab1->CopyArrayBufferBytes(0, 0, ab2, 0)"
    );
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(6, 0, Local::from_local_shared_array_buffer(ab2), 6),
        c"0 == ab1->CopyArrayBufferBytes(6, 0, ab2, 6)"
    );
    check_eq_2!(
        0,
        ab1.copy_array_buffer_bytes(0, 4, Local::from_local_shared_array_buffer(ab2), 6),
        c"0 == ab1->CopyArrayBufferBytes(0, 4, ab2, 6)"
    );
    check_eq!(
        0,
        rt::memcmp(ab2.data(), c"ABCD".p().cast::<rt::c_void>(), 4usize),
        c"0 == std::memcmp(ab2->Data(), \"ABCD\", 4)"
    );
    check_eq_2!(
        4,
        ab1.copy_array_buffer_bytes(0, 6, Local::from_local_shared_array_buffer(ab2), 0),
        c"4 == ab1->CopyArrayBufferBytes(0, 6, ab2, 0)"
    );
    check_eq!(
        0,
        rt::memcmp(ab2.data(), c"1234".p().cast::<rt::c_void>(), 4usize),
        c"0 == std::memcmp(ab2->Data(), \"1234\", 4)"
    );
    check_eq_2!(
        2,
        ab1.copy_array_buffer_bytes(0, 6, Local::from_local_shared_array_buffer(ab2), 2),
        c"2 == ab1->CopyArrayBufferBytes(0, 6, ab2, 2)"
    );
    check_eq!(
        0,
        rt::memcmp(ab2.data(), c"1212".p().cast::<rt::c_void>(), 4usize),
        c"0 == std::memcmp(ab2->Data(), \"1212\", 4)"
    );
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_SHARED_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_shared_array_buffer_copy_array_buffer_bytes() {
    REGISTER_TEST_SHARED_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p().construct(
        Some(test_shared_array_buffer_copy_array_buffer_bytes),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"SharedArrayBuffer_CopyArrayBufferBytes".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_SHARED_ARRAY_BUFFER_COPY_ARRAY_BUFFER_BYTES.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detach_callback_non_wrapped() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    // Detaching an unwrapped ArrayBuffer should not trigger the callback.
    isolate.set_array_buffer_detach_callback(Some(|_: *mut Isolate, _: usize| {
        check!(false, c"false");
    }));
    let unwrapped_ab = ArrayBuffer::make_usize(isolate, 16, BackingStoreInitializationMode::ZeroInitialized);
    unwrapped_ab.detach_with_key(Local::new()).check();
    isolate.set_array_buffer_detach_callback(None);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_NON_WRAPPED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detach_callback_non_wrapped() {
    REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_NON_WRAPPED.p().construct(
        Some(test_array_buffer_detach_callback_non_wrapped),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_DetachCallback_NonWrapped".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_NON_WRAPPED.p());
}

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_detach_callback_wrapped() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
    let _scope = rt::scoped(HandleScope::new(isolate));
    isolate.set_array_buffer_detach_callback(Some(|isolate: *mut Isolate, buffer: usize| {
        let isolate = Ptr::new(isolate);
        let buffer: Local<ArrayBuffer> = rt::same_bytes(buffer);
        let wrapper = Object::unwrap::<
            { cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG },
            TestArrayBufferDetachCallbackWrappedWrapper,
        >(isolate, Ptr::to(&mut Local::<Object>::from_local_array_buffer(buffer)));
        check_not_null!(wrapper, c"(wrapper) != nullptr");
        wrapper.m().detach_count = wrapper.detach_count.wrapping_add(1);
    }));
    // Detaching a wrapped ArrayBuffer should trigger the callback once.
    let wrapped_ab = ArrayBuffer::make_usize(isolate, 16, BackingStoreInitializationMode::ZeroInitialized);
    let wrapper = make_garbage_collected::<TestArrayBufferDetachCallbackWrappedWrapper>(
        isolate.get_cpp_heap().get_allocation_handle(),
    );
    Object::wrap_first_v8_internal_wrappable_tag(
        isolate,
        Ptr::to(&mut Local::<Object>::from_local_array_buffer(wrapped_ab)),
        wrapper.cast(),
    );
    wrapped_ab.detach_with_key(Local::new()).check();
    check_eq!(1, wrapper.detach_count, c"1 == wrapper->detach_count");
    // Detaching an already detached ArrayBuffer should not trigger the callback
    // again.
    wrapped_ab.detach_with_key(Local::new()).check();
    check_eq!(1, wrapper.detach_count, c"1 == wrapper->detach_count");
    isolate.set_array_buffer_detach_callback(None);
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_detach_callback_wrapped() {
    REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED.p().construct(
        Some(test_array_buffer_detach_callback_wrapped),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBuffer_DetachCallback_Wrapped".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED.p());
}

impl TestArrayBufferDetachCallbackWrappedWrapper {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: ObjectWrappable::new(), detach_count: 0 };
        this.vptr = Ptr::new(rt::table!(TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED_WRAPPER_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_destroy(&self) {
        ((*self.p().cast::<Ptr<TestArrayBufferDetachCallbackWrappedWrapperVtable>>()).destroy)(self.p().raw())
    }

    #[inline]
    pub unsafe fn destroy(&self) { ObjectWrappable::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBufferDetachCallbackWrappedWrapper {
    pub base: ObjectWrappable,
    pub detach_count: i32,
}

rt::derives!(TestArrayBufferDetachCallbackWrappedWrapper, base: ObjectWrappable);

impl TestArrayBufferDetachCallbackWrappedWrapper {
    #[inline]
    pub unsafe fn trace(&self, visitor: Ptr<Visitor>) {}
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
    type_info: ptr::null(),
    slots: TestArrayBufferDetachCallbackWrappedWrapperVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        get_human_readable_name: |p0| unsafe {
            Ptr::new(p0 as *mut ObjectWrappable).get_human_readable_name().raw() as *const i8
        },
        get_wrapper_type_info: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut ObjectWrappable).get_wrapper_type_info();
            p_.raw() as *const ObjectWrapperTypeInfo
        },
        trace: |p0, p1| unsafe { (*p0).trace(Ptr::new(p1)) },
    },
},));

rt::forward!(TestArrayBufferDetachCallbackWrappedWrapper as allocation::New: new() -> Self = Self::new);
#[cfg(not(feature = "libv8.so"))]
rt::forward!(TestArrayBufferDetachCallbackWrappedWrapper as Trace: trace(&self, visitor: Ptr<Visitor>) = Self::trace);

#[cfg(feature = "cctest")]
pub unsafe fn test_array_buffer_base_methods() {
    rt::object!(env = LocalContext::construct(Ptr::null(), Local::new(), Local::new()));
    let isolate = env.isolate();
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
    check!(ab.is_array_buffer_base(), c"ab->IsArrayBufferBase()");
    check!(ab.is_array_buffer(), c"ab->IsArrayBuffer()");
    check!(!ab.is_shared_array_buffer(), c"!ab->IsSharedArrayBuffer()");
    check!(!ab.is_shared(), c"!ab->IsShared()");
    check!(ab.is_detachable(), c"ab->IsDetachable()");
    check!(!ab.was_detached(), c"!ab->WasDetached()");
    check!(!ab.is_immutable(), c"!ab->IsImmutable()");
    check!(!ab.is_resizable_by_user_java_script(), c"!ab->IsResizableByUserJavaScript()");
    check_eq!(8, ab.byte_length(), c"8u == ab->ByteLength()");
    check_eq!(8, ab.max_byte_length(), c"8u == ab->MaxByteLength()");
    check!(sab.is_array_buffer_base(), c"sab->IsArrayBufferBase()");
    check!(!sab.is_array_buffer(), c"!sab->IsArrayBuffer()");
    check!(sab.is_shared_array_buffer(), c"sab->IsSharedArrayBuffer()");
    check!(sab.is_shared(), c"sab->IsShared()");
    check!(!sab.is_detachable(), c"!sab->IsDetachable()");
    check!(!sab.was_detached(), c"!sab->WasDetached()");
    check!(!sab.is_immutable(), c"!sab->IsImmutable()");
    check!(!sab.is_resizable_by_user_java_script(), c"!sab->IsResizableByUserJavaScript()");
    check_eq!(8, sab.byte_length(), c"8u == sab->ByteLength()");
    check_eq!(8, sab.max_byte_length(), c"8u == sab->MaxByteLength()");
    check!(!undefined(isolate).is_array_buffer_base(), c"!v8::Undefined(isolate)->IsArrayBufferBase()");
    check!(!rt::scoped(ab.get_backing_store()).0.is_shared(), c"!ab->GetBackingStore()->IsShared()");
    check!(rt::scoped(sab.get_backing_store()).0.is_shared(), c"sab->GetBackingStore()->IsShared()");
    rt::memcpy_inline(ab.data(), c"12345678".p().cast::<rt::c_void>(), 8usize);
    check_eq!(8, ab.copy_array_buffer_bytes(0, 8, sab, 0), c"8u == ab->CopyArrayBufferBytes(0, 8, sab, 0)");
    check_eq!(
        0,
        rt::memcmp(sab.data(), c"12345678".p().cast::<rt::c_void>(), 8usize),
        c"0 == std::memcmp(sab->Data(), \"12345678\", 8)"
    );
    rt::memcpy_inline(sab.data(), c"abcdefgh".p().cast::<rt::c_void>(), 8usize);
    check_eq!(8, sab.copy_array_buffer_bytes(0, 8, ab, 0), c"8u == sab->CopyArrayBufferBytes(0, 8, ab, 0)");
    check_eq!(
        0,
        rt::memcmp(ab.data(), c"abcdefgh".p().cast::<rt::c_void>(), 8usize),
        c"0 == std::memcmp(ab->Data(), \"abcdefgh\", 8)"
    );
    ab.as_array_buffer().detach_with_key(Local::new()).check();
    check!(ab.was_detached(), c"ab->WasDetached()");
    check_eq!(0, sab.copy_array_buffer_bytes(0, 8, ab, 0), c"0u == sab->CopyArrayBufferBytes(0, 8, ab, 0)");
    check_eq!(0, ab.copy_array_buffer_bytes(0, 8, sab, 0), c"0u == ab->CopyArrayBufferBytes(0, 8, sab, 0)");
}

#[cfg(feature = "cctest")]
pub static REGISTER_TEST_ARRAY_BUFFER_BASE_METHODS: rt::Global<CcTest> = rt::Global::zeroed();

#[cfg(feature = "cctest")]
pub unsafe fn start_register_test_array_buffer_base_methods() {
    REGISTER_TEST_ARRAY_BUFFER_BASE_METHODS.p().construct(
        Some(test_array_buffer_base_methods),
        c"../../test/cctest/test-api-array-buffer.cc".p(),
        c"ArrayBufferBase_Methods".p(),
        true,
        true,
        Ptr::null(),
        None,
    );
    rt::at_exit!(REGISTER_TEST_ARRAY_BUFFER_BASE_METHODS.p());
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/test/cctest/test_api_array_buffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
