// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/cctest/test-api-array-buffer.cc
// What libv8.so has in another form than test/cctest/test_api_array_buffer.rs, or alone.

use super::*;
use crate::include::v8_array_buffer::ArrayBufferAllocatorVtable;

impl RestrictedAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.underlying_allocator.is_null() {
            ((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).delete)(
                self.underlying_allocator.raw(),
            );
        }
        ArrayBufferAllocator::destroy(self);
    }

    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate)(
            self.underlying_allocator.raw(),
            length,
        ))
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate_uninitialized)(
            self.underlying_allocator.raw(),
            length,
        ))
    }

    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        ((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).free)(
            self.underlying_allocator.raw(),
            data.raw(),
            length,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestrictedAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut RestrictedAllocator),
    pub delete: unsafe extern "C" fn(*mut RestrictedAllocator),
    pub allocate: unsafe extern "C" fn(*mut RestrictedAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut RestrictedAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut RestrictedAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe extern "C" fn(*const RestrictedAllocator) -> usize,
    pub get_page_allocator: unsafe extern "C" fn(*mut RestrictedAllocator) -> *mut PageAllocator,
}

unsafe extern "C" fn restricted_allocator_vtable_destroy(p0: *mut RestrictedAllocator) { (*p0).destroy() }

unsafe extern "C" fn restricted_allocator_vtable_delete(p0: *mut RestrictedAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn restricted_allocator_vtable_allocate(p0: *mut RestrictedAllocator, p1: usize) -> *mut rt::c_void {
    (*p0).allocate(p1).raw()
}

unsafe extern "C" fn restricted_allocator_vtable_allocate_uninitialized(
    p0: *mut RestrictedAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate_uninitialized(p1).raw()
}

unsafe extern "C" fn restricted_allocator_vtable_free(p0: *mut RestrictedAllocator, p1: *mut rt::c_void, p2: usize) {
    (*p0).free(Ptr::new(p1), p2)
}

unsafe extern "C" fn restricted_allocator_vtable_max_allocation_size(p0: *const RestrictedAllocator) -> usize {
    (*p0).max_allocation_size()
}

unsafe extern "C" fn restricted_allocator_vtable_get_page_allocator(
    p0: *mut RestrictedAllocator,
) -> *mut PageAllocator {
    let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
    p_.raw()
}

pub static RESTRICTED_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<RestrictedAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RestrictedAllocatorVtable {
            destroy: restricted_allocator_vtable_destroy,
            delete: restricted_allocator_vtable_delete,
            allocate: restricted_allocator_vtable_allocate,
            allocate_uninitialized: restricted_allocator_vtable_allocate_uninitialized,
            free: restricted_allocator_vtable_free,
            max_allocation_size: restricted_allocator_vtable_max_allocation_size,
            get_page_allocator: restricted_allocator_vtable_get_page_allocator,
        },
    },));

impl TotalAllocator {
    #[inline]
    pub unsafe fn destroy(&self) {
        check!(self.remaining.load(MEMORY_ORDER_SEQ_CST) == self.limit, c"remaining_.load() == limit_");
        if !self.underlying_allocator.is_null() {
            ((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).delete)(
                self.underlying_allocator.raw(),
            );
        }
        ArrayBufferAllocator::destroy(self);
    }

    #[inline]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        if length > self.remaining.load(MEMORY_ORDER_SEQ_CST) {
            return Ptr::null();
        }
        let result = Ptr::new(((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate)(
            self.underlying_allocator.raw(),
            length,
        ));
        self.update(0usize.wrapping_sub(length) as isize);
        result
    }

    #[inline]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        if length > self.remaining.load(MEMORY_ORDER_SEQ_CST) {
            return Ptr::null();
        }
        let result = Ptr::new(((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>())
            .allocate_uninitialized)(self.underlying_allocator.raw(), length));
        self.update(0usize.wrapping_sub(length) as isize);
        result
    }

    #[inline]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        self.update(length as isize);
        ((*self.underlying_allocator.cast::<Ptr<ArrayBufferAllocatorVtable>>()).free)(
            self.underlying_allocator.raw(),
            data.raw(),
            length,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TotalAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut TotalAllocator),
    pub delete: unsafe extern "C" fn(*mut TotalAllocator),
    pub allocate: unsafe extern "C" fn(*mut TotalAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut TotalAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut TotalAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe extern "C" fn(*const TotalAllocator) -> usize,
    pub get_page_allocator: unsafe extern "C" fn(*mut TotalAllocator) -> *mut PageAllocator,
}

unsafe extern "C" fn total_allocator_vtable_destroy(p0: *mut TotalAllocator) { (*p0).destroy() }

unsafe extern "C" fn total_allocator_vtable_delete(p0: *mut TotalAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn total_allocator_vtable_allocate(p0: *mut TotalAllocator, p1: usize) -> *mut rt::c_void {
    (*p0).allocate(p1).raw()
}

unsafe extern "C" fn total_allocator_vtable_allocate_uninitialized(
    p0: *mut TotalAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate_uninitialized(p1).raw()
}

unsafe extern "C" fn total_allocator_vtable_free(p0: *mut TotalAllocator, p1: *mut rt::c_void, p2: usize) {
    (*p0).free(Ptr::new(p1), p2)
}

unsafe extern "C" fn total_allocator_vtable_max_allocation_size(p0: *const TotalAllocator) -> usize {
    (*p0).max_allocation_size()
}

unsafe extern "C" fn total_allocator_vtable_get_page_allocator(p0: *mut TotalAllocator) -> *mut PageAllocator {
    let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
    p_.raw()
}

pub static TOTAL_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<TotalAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TotalAllocatorVtable {
        destroy: total_allocator_vtable_destroy,
        delete: total_allocator_vtable_delete,
        allocate: total_allocator_vtable_allocate,
        allocate_uninitialized: total_allocator_vtable_allocate_uninitialized,
        free: total_allocator_vtable_free,
        max_allocation_size: total_allocator_vtable_max_allocation_size,
        get_page_allocator: total_allocator_vtable_get_page_allocator,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSkipArrayBufferBackingStoreDuringGCClosure {
    pub _empty: u8,
}

impl TestSkipArrayBufferBackingStoreDuringGCClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Ptr<rt::c_void>, p2: usize, p3: Ptr<rt::c_void>) { rt::zeroed!(Self).call(p1, p2, p3); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut rt::c_void, p1: usize, p2: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, p1: Ptr<rt::c_void>, p2: usize, p3: Ptr<rt::c_void>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSkipArrayBufferDuringScavengeClosure {
    pub _empty: u8,
}

impl TestSkipArrayBufferDuringScavengeClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Ptr<rt::c_void>, p2: usize, p3: Ptr<rt::c_void>) { rt::zeroed!(Self).call(p1, p2, p3); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut rt::c_void, p1: usize, p2: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), p1, Ptr::new(p2))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut rt::c_void, usize, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, p1: Ptr<rt::c_void>, p2: usize, p3: Ptr<rt::c_void>) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DummyAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut DummyAllocator),
    pub delete: unsafe extern "C" fn(*mut DummyAllocator),
    pub allocate: unsafe extern "C" fn(*mut DummyAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut DummyAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut DummyAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe extern "C" fn(*const DummyAllocator) -> usize,
    pub get_page_allocator: unsafe extern "C" fn(*mut DummyAllocator) -> *mut PageAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullptrAllocatorVtable {
    pub destroy: unsafe extern "C" fn(*mut NullptrAllocator),
    pub delete: unsafe extern "C" fn(*mut NullptrAllocator),
    pub allocate: unsafe extern "C" fn(*mut NullptrAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe extern "C" fn(*mut NullptrAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe extern "C" fn(*mut NullptrAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe extern "C" fn(*const NullptrAllocator) -> usize,
    pub get_page_allocator: unsafe extern "C" fn(*mut NullptrAllocator) -> *mut PageAllocator,
}

unsafe extern "C" fn nullptr_allocator_vtable_destroy(p0: *mut NullptrAllocator) { (*p0).destroy() }

unsafe extern "C" fn nullptr_allocator_vtable_delete(p0: *mut NullptrAllocator) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn nullptr_allocator_vtable_allocate(p0: *mut NullptrAllocator, p1: usize) -> *mut rt::c_void {
    (*p0).allocate(p1).raw()
}

unsafe extern "C" fn nullptr_allocator_vtable_allocate_uninitialized(
    p0: *mut NullptrAllocator,
    p1: usize,
) -> *mut rt::c_void {
    (*p0).allocate_uninitialized(p1).raw()
}

unsafe extern "C" fn nullptr_allocator_vtable_free(p0: *mut NullptrAllocator, p1: *mut rt::c_void, p2: usize) {
    (*p0).free(Ptr::new(p1), p2)
}

unsafe extern "C" fn nullptr_allocator_vtable_max_allocation_size(p0: *const NullptrAllocator) -> usize {
    Ptr::new(p0 as *mut ArrayBufferAllocator).max_allocation_size()
}

unsafe extern "C" fn nullptr_allocator_vtable_get_page_allocator(p0: *mut NullptrAllocator) -> *mut PageAllocator {
    let p_ = Ptr::new(p0 as *mut ArrayBufferAllocator).get_page_allocator();
    p_.raw()
}

pub static NULLPTR_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<NullptrAllocatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: NullptrAllocatorVtable {
        destroy: nullptr_allocator_vtable_destroy,
        delete: nullptr_allocator_vtable_delete,
        allocate: nullptr_allocator_vtable_allocate,
        allocate_uninitialized: nullptr_allocator_vtable_allocate_uninitialized,
        free: nullptr_allocator_vtable_free,
        max_allocation_size: nullptr_allocator_vtable_max_allocation_size,
        get_page_allocator: nullptr_allocator_vtable_get_page_allocator,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBufferDetachCallbackNonWrappedClosure {
    pub _empty: u8,
}

impl TestArrayBufferDetachCallbackNonWrappedClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Ptr<Isolate>, p2: Local<ArrayBuffer>) { rt::zeroed!(Self).call(p1, p2); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut Isolate, p1: u64) { Self::__invoke(Ptr::new(p0), rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut Isolate, u64)> { Some(Self::__invoke_c) }

    #[inline]
    pub unsafe fn call(&self, p1: Ptr<Isolate>, p2: Local<ArrayBuffer>) {
        check!(false, c"false");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBufferDetachCallbackWrappedWrapperVtable {
    pub destroy: unsafe extern "C" fn(*mut TestArrayBufferDetachCallbackWrappedWrapper),
    pub delete: unsafe extern "C" fn(*mut TestArrayBufferDetachCallbackWrappedWrapper),
    pub get_human_readable_name: unsafe extern "C" fn(*const TestArrayBufferDetachCallbackWrappedWrapper) -> *const i8,
    pub get_wrapper_type_info:
        unsafe extern "C" fn(*const TestArrayBufferDetachCallbackWrappedWrapper) -> *const ObjectWrapperTypeInfo,
    pub trace: unsafe extern "C" fn(*const TestArrayBufferDetachCallbackWrappedWrapper, *mut Visitor),
}

unsafe extern "C" fn test_array_buffer_detach_callback_wrapped_wrapper_vtable_destroy(
    p0: *mut TestArrayBufferDetachCallbackWrappedWrapper,
) {
    (*p0).destroy()
}

unsafe extern "C" fn test_array_buffer_detach_callback_wrapped_wrapper_vtable_delete(
    p0: *mut TestArrayBufferDetachCallbackWrappedWrapper,
) {
    (*p0).destroy();
    GarbageCollected::<ObjectWrappable>::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn test_array_buffer_detach_callback_wrapped_wrapper_vtable_get_human_readable_name(
    p0: *const TestArrayBufferDetachCallbackWrappedWrapper,
) -> *const i8 {
    Ptr::new(p0 as *mut ObjectWrappable).get_human_readable_name().raw()
}

unsafe extern "C" fn test_array_buffer_detach_callback_wrapped_wrapper_vtable_get_wrapper_type_info(
    p0: *const TestArrayBufferDetachCallbackWrappedWrapper,
) -> *const ObjectWrapperTypeInfo {
    let p_ = Ptr::new(p0 as *mut ObjectWrappable).get_wrapper_type_info();
    p_.raw()
}

unsafe extern "C" fn test_array_buffer_detach_callback_wrapped_wrapper_vtable_trace(
    p0: *const TestArrayBufferDetachCallbackWrappedWrapper,
    p1: *mut Visitor,
) {
    (*p0).trace(Ptr::new(p1))
}

pub static TEST_ARRAY_BUFFER_DETACH_CALLBACK_WRAPPED_WRAPPER_VTABLE: rt::Const<(
    rt::VTable<TestArrayBufferDetachCallbackWrappedWrapperVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestArrayBufferDetachCallbackWrappedWrapperVtable {
        destroy: test_array_buffer_detach_callback_wrapped_wrapper_vtable_destroy,
        delete: test_array_buffer_detach_callback_wrapped_wrapper_vtable_delete,
        get_human_readable_name: test_array_buffer_detach_callback_wrapped_wrapper_vtable_get_human_readable_name,
        get_wrapper_type_info: test_array_buffer_detach_callback_wrapped_wrapper_vtable_get_wrapper_type_info,
        trace: test_array_buffer_detach_callback_wrapped_wrapper_vtable_trace,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestArrayBufferDetachCallbackWrappedClosure {
    pub _empty: u8,
}

impl TestArrayBufferDetachCallbackWrappedClosure {
    #[inline]
    pub unsafe fn __invoke(isolate: Ptr<Isolate>, buffer: Local<ArrayBuffer>) {
        rt::zeroed!(Self).call(isolate, buffer);
    }

    pub unsafe extern "C" fn __invoke_c(p0: *mut Isolate, p1: u64) { Self::__invoke(Ptr::new(p0), rt::same_bytes(p1)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut Isolate, u64)> { Some(Self::__invoke_c) }

    #[inline]
    pub unsafe fn call(&self, isolate: Ptr<Isolate>, buffer: Local<ArrayBuffer>) {
        let wrapper = Object::unwrap::<
            { cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG },
            TestArrayBufferDetachCallbackWrappedWrapper,
        >(isolate, Ptr::to(&mut Local::<Object>::from_local_array_buffer(buffer)));
        check_not_null!(wrapper, c"(wrapper) != nullptr");
        wrapper.m().detach_count = wrapper.detach_count.wrapping_add(1);
    }
}
