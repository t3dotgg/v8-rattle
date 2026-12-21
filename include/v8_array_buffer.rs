// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-array-buffer.h

use std::ptr;
use crate::include::v8_internal::MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX;
use crate::include::v8_object::Object;
use crate::include::v8_platform::PageAllocator;
use crate::include::v8_value::Value;
use rt::{Place as _, Ptr, Text as _};

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BackingStoreInitializationMode {
    ZeroInitialized,
    Uninitialized,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BackingStoreOnFailureMode {
    ReturnNull,
    OutOfMemory,
}

/// A wrapper around the backing store (i.e. the raw memory) of an array buffer.
/// See a document linked in http://crbug.com/v8/9908 for more information.
///
/// The allocation and destruction of backing stores is generally managed by
/// V8. Clients should always use standard C++ memory ownership types (i.e.
/// std::unique_ptr and std::shared_ptr) to manage lifetimes of backing stores
/// properly, since V8 internal objects may alias backing stores.
///
/// This object does not keep the underlying |ArrayBuffer::Allocator| alive by
/// default. Use Isolate::CreateParams::array_buffer_allocator_shared when
/// creating the Isolate to make it hold a reference to the allocator itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStore {
    pub _empty: u8,
}

impl BackingStore {
    /// Prevent implicit instantiation of operator delete with size_t argument.
    /// The size_t argument would be incorrect because ptr points to the
    /// internal BackingStore object.
    #[inline]
    pub unsafe fn operator_delete(ptr: Ptr<rt::c_void>) { rt::operator_delete(ptr); }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn empty_deleter_plain(p0: *mut rt::c_void, p1: usize, p2: *mut rt::c_void) {
        Self::empty_deleter(Ptr::new(p0), p1, Ptr::new(p2))
    }
}

/// A base class for an instance of the built-in ArrayBuffer or SharedArrayBuffer
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferBase {
    pub _empty: u8,
}

impl ArrayBufferBase {
    pub const INTERNAL_FIELD_COUNT: i32 = 0;

    pub const EMBEDDER_FIELD_COUNT: i32 = Self::INTERNAL_FIELD_COUNT;

    pub const MAX_BYTE_LENGTH: usize = MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX;
}

rt::derives!(ArrayBufferBase as Object);

/// An instance of the built-in ArrayBuffer constructor (ES6 draft 15.13.5).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuffer {
    pub _empty: u8,
}

/// A thread-safe allocator that V8 uses to allocate |ArrayBuffer|'s memory.
/// The allocator is a global V8 setting. It has to be set via
/// Isolate::CreateParams.
///
/// Memory allocated through this allocator by V8 is accounted for as external
/// memory by V8. Note that V8 keeps track of the memory for all internalized
/// |ArrayBuffer|s. Responsibility for tracking external memory (using
/// Isolate::adjust_amount_of_external_allocated_memory) is handed over to the
/// embedder upon externalization and taken over upon internalization (creating
/// an internalized buffer from an existing buffer).
///
/// Note that it is unsafe to call back into V8 from any of the allocator
/// functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferAllocator {
    pub vptr: Ptr<rt::Table>,
}

impl ArrayBufferAllocator {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ArrayBufferAllocatorVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate |length| bytes. Return nullptr if allocation is not successful.
    /// Memory should be initialized to zeroes.
    #[inline(always)]
    pub unsafe fn allocate(&self, length: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate)(self.p().raw(), length))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Allocate |length| bytes. Return nullptr if allocation is not successful.
    /// Memory does not have to be initialized.
    #[inline(always)]
    pub unsafe fn allocate_uninitialized(&self, length: usize) -> Ptr<rt::c_void> {
        Ptr::new(((*self.p().cast::<Ptr<ArrayBufferAllocatorVtable>>()).allocate_uninitialized)(self.p().raw(), length))
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Free the memory block of size |length|, pointed to by |data|.
    /// That memory is guaranteed to be previously allocated by |Allocate|.
    #[inline(always)]
    pub unsafe fn free(&self, data: Ptr<rt::c_void>, length: usize) {
        ((*self.p().cast::<Ptr<ArrayBufferAllocatorVtable>>()).free)(self.p().raw(), data.raw(), length)
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_max_allocation_size(&self) -> usize {
        ((*self.p().cast::<Ptr<ArrayBufferAllocatorVtable>>()).max_allocation_size)(self.p().raw())
    }

    /// Returns a size_t that determines the largest ArrayBuffer that can be
    /// allocated.  Override if your Allocator is more restrictive than the
    /// default.  Will only be called once, and the value returned will be
    /// cached.
    /// Should not return a value that is larger than MAX_BYTE_LENGTH.
    #[inline]
    pub unsafe fn max_allocation_size(&self) -> usize { ArrayBufferBase::MAX_BYTE_LENGTH }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn dyn_get_page_allocator(&self) -> Ptr<PageAllocator> {
        Ptr::new(((*self.p().cast::<Ptr<ArrayBufferAllocatorVtable>>()).get_page_allocator)(self.p().raw()))
    }

    /// Returns page allocator used by this Allocator instance.
    ///
    /// When the sandbox used by Allocator it is expected that this returns
    /// sandbox's page allocator.
    /// Otherwise, it should return system page allocator.
    #[inline]
    pub unsafe fn get_page_allocator(&self) -> Ptr<PageAllocator> { Ptr::null() }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferAllocatorVtable {
    pub destroy: unsafe fn(*mut ArrayBufferAllocator),
    pub delete: unsafe fn(*mut ArrayBufferAllocator),
    pub allocate: unsafe fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub allocate_uninitialized: unsafe fn(*mut ArrayBufferAllocator, usize) -> *mut rt::c_void,
    pub free: unsafe fn(*mut ArrayBufferAllocator, *mut rt::c_void, usize),
    pub max_allocation_size: unsafe fn(*const ArrayBufferAllocator) -> usize,
    pub get_page_allocator: unsafe fn(*mut ArrayBufferAllocator) -> *mut PageAllocator,
}

impl ArrayBufferAllocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: Ptr::new(rt::table!(ARRAY_BUFFER_ALLOCATOR_VTABLE)) } }
}

#[cfg(not(feature = "libv8.so"))]
pub static ARRAY_BUFFER_ALLOCATOR_VTABLE: rt::Const<(rt::VTable<ArrayBufferAllocatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ArrayBufferAllocatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            allocate: |p0, p1| rt::pure_virtual(),
            allocate_uninitialized: |p0, p1| rt::pure_virtual(),
            free: |p0, p1, p2| rt::pure_virtual(),
            max_allocation_size: |p0| unsafe { (*p0).max_allocation_size() },
            get_page_allocator: |p0| unsafe {
                let p_ = (*p0).get_page_allocator();
                p_.raw()
            },
        },
    },));

impl ArrayBuffer {
    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> { value.cast() }
}

rt::derives!(ArrayBuffer as ArrayBufferBase);

// Defined using gn arg `v8_array_buffer_view_internal_field_count`.

/// A base class for an instance of one of "views" over ArrayBuffer,
/// including TypedArrays and DataView (ES6 draft 15.13).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferView {
    pub _empty: u8,
}

impl ArrayBufferView {
    pub const INTERNAL_FIELD_COUNT: i32 = 0;

    pub const EMBEDDER_FIELD_COUNT: i32 = Self::INTERNAL_FIELD_COUNT;
}

rt::derives!(ArrayBufferView as Object);

/// An instance of DataView constructor (ES6 draft 15.13.7).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataView {
    pub _empty: u8,
}

impl DataView {
    #[inline(always)]
    pub unsafe fn cast(value: Ptr<Value>) -> Ptr<Self> { value.cast() }
}

rt::derives!(DataView as ArrayBufferView);

/// An instance of the built-in SharedArrayBuffer constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedArrayBuffer {
    pub _empty: u8,
}

rt::derives!(SharedArrayBuffer as ArrayBufferBase);

#[cfg(feature = "libv8.so")]
#[path = "../embed/include/v8_array_buffer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
