// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-array-buffer.h

use crate::include::v8_internal::kMaxSafeBufferSizeForSandbox;
use crate::include::v8_platform::PageAllocator;
use crate::include::v8_value::Value;

pub type BackingStoreInitializationMode = i32;
pub mod backing_store_initialization_mode {
    pub const kZeroInitialized: i32 = 0;
    pub const kUninitialized: i32 = 1;
}

pub type BackingStoreOnFailureMode = i32;
pub mod backing_store_on_failure_mode {
    pub const kReturnNull: i32 = 0;
    pub const kOutOfMemory: i32 = 1;
}

/// *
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
    /// *
    /// Prevent implicit instantiation of operator delete with size_t argument.
    /// The size_t argument would be incorrect because ptr points to the
    /// internal BackingStore object.
    #[inline]
    pub unsafe fn op_delete(ptr: *mut rt::c_void) { rt::operator_delete(ptr); }
}

/// *
/// A base class for an instance of the built-in ArrayBuffer or SharedArrayBuffer
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferBase {
    pub _empty: u8,
}

impl ArrayBufferBase {
    pub const kInternalFieldCount: i32 = 0;

    pub const kEmbedderFieldCount: i32 = Self::kInternalFieldCount;

    pub const kMaxByteLength: usize = kMaxSafeBufferSizeForSandbox;
}

/// *
/// An instance of the built-in ArrayBuffer constructor (ES6 draft 15.13.5).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuffer {
    pub _empty: u8,
}

/// *
/// A thread-safe allocator that V8 uses to allocate |ArrayBuffer|'s memory.
/// The allocator is a global V8 setting. It has to be set via
/// Isolate::CreateParams.
///
/// Memory allocated through this allocator by V8 is accounted for as external
/// memory by V8. Note that V8 keeps track of the memory for all internalized
/// |ArrayBuffer|s. Responsibility for tracking external memory (using
/// Isolate::AdjustAmountOfExternalAllocatedMemory) is handed over to the
/// embedder upon externalization and taken over upon internalization (creating
/// an internalized buffer from an existing buffer).
///
/// Note that it is unsafe to call back into V8 from any of the allocator
/// functions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuffer_Allocator_vtable {
    pub destroy: unsafe fn(*mut ArrayBuffer_Allocator),
    pub delete: unsafe fn(*mut ArrayBuffer_Allocator),
    pub Allocate: unsafe fn(*mut ArrayBuffer_Allocator, usize) -> *mut rt::c_void,
    pub AllocateUninitialized: unsafe fn(*mut ArrayBuffer_Allocator, usize) -> *mut rt::c_void,
    pub Free: unsafe fn(*mut ArrayBuffer_Allocator, *mut rt::c_void, usize),
    pub MaxAllocationSize: unsafe fn(*const ArrayBuffer_Allocator) -> usize,
    pub GetPageAllocator: unsafe fn(*mut ArrayBuffer_Allocator) -> *mut PageAllocator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBuffer_Allocator {
    pub vptr: *const rt::Table,
}

pub static ArrayBuffer_Allocator_VTABLE: rt::Const<(rt::VTable<ArrayBuffer_Allocator_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ArrayBuffer_Allocator_vtable {
            destroy: ArrayBuffer_Allocator::dtor,
            delete: |p0| unsafe {
                ArrayBuffer_Allocator::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Allocate: |p0, p1| rt::pure_virtual(),
            AllocateUninitialized: |p0, p1| rt::pure_virtual(),
            Free: |p0, p1, p2| rt::pure_virtual(),
            MaxAllocationSize: ArrayBuffer_Allocator::MaxAllocationSize,
            GetPageAllocator: ArrayBuffer_Allocator::GetPageAllocator,
        },
    },));

impl ArrayBuffer_Allocator {
    #[inline]
    pub unsafe fn new() -> Self { Self { vptr: &raw const ArrayBuffer_Allocator_VTABLE.0.0.slots as *const rt::Table } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    /// *
    /// Returns a size_t that determines the largest ArrayBuffer that can be
    /// allocated.  Override if your Allocator is more restrictive than the
    /// default.  Will only be called once, and the value returned will be
    /// cached.
    /// Should not return a value that is larger than kMaxByteLength.
    #[inline]
    pub unsafe fn MaxAllocationSize(this: *const Self) -> usize { ArrayBufferBase::kMaxByteLength }

    /// *
    /// Returns page allocator used by this Allocator instance.
    ///
    /// When the sandbox used by Allocator it is expected that this returns
    /// sandbox's page allocator.
    /// Otherwise, it should return system page allocator.
    #[inline]
    pub unsafe fn GetPageAllocator(this: *mut Self) -> *mut PageAllocator { std::ptr::null_mut::<PageAllocator>() }
}

impl ArrayBuffer {
    #[inline(always)]
    pub unsafe fn Cast(value: *mut Value) -> *mut Self { value as *mut Self }
}

// Defined using gn arg `v8_array_buffer_view_internal_field_count`.

/// *
/// A base class for an instance of one of "views" over ArrayBuffer,
/// including TypedArrays and DataView (ES6 draft 15.13).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayBufferView {
    pub _empty: u8,
}

impl ArrayBufferView {
    pub const kInternalFieldCount: i32 = 0;

    pub const kEmbedderFieldCount: i32 = Self::kInternalFieldCount;
}

/// *
/// An instance of DataView constructor (ES6 draft 15.13.7).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataView {
    pub _empty: u8,
}

impl DataView {
    #[inline(always)]
    pub unsafe fn Cast(value: *mut Value) -> *mut Self { value as *mut Self }
}

/// *
/// An instance of the built-in SharedArrayBuffer constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedArrayBuffer {
    pub _empty: u8,
}
