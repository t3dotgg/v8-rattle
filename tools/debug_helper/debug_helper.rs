// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-helper.h

use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_3dab3;
use crate::tools::debug_helper::get_object_properties::{
    _v8_debug_helper_Free_ObjectPropertiesResult, _v8_debug_helper_Free_StackFrameResult,
    _v8_debug_helper_GetObjectProperties, _v8_debug_helper_GetStackFrame,
};

// This file defines the public interface to v8_debug_helper.

/// Possible results when attempting to fetch memory from the debuggee.
pub type MemoryAccessResult = i32;
pub mod memory_access_result {
    pub const kOk: i32 = 0;
    pub const kAddressNotValid: i32 = 1;
    /// Possible in incomplete dump.
    pub const kAddressValidButInaccessible: i32 = 2;
}

/// Information about how this tool discovered the type of the object.
pub type TypeCheckResult = i32;
pub mod type_check_result {
    /// Success cases:
    pub const kSmi: i32 = 0;
    pub const kWeakRef: i32 = 1;
    pub const kUsedMap: i32 = 2;
    pub const kKnownMapPointer: i32 = 3;
    pub const kUsedTypeHint: i32 = 4;
    /// Failure cases:
    /// Caller must provide the heap range somehow.
    pub const kUnableToDecompress: i32 = 5;
    pub const kObjectPointerInvalid: i32 = 6;
    /// Possible in incomplete dump.
    pub const kObjectPointerValidButInaccessible: i32 = 7;
    pub const kMapPointerInvalid: i32 = 8;
    /// Possible in incomplete dump.
    pub const kMapPointerValidButInaccessible: i32 = 9;
    pub const kUnknownInstanceType: i32 = 10;
    pub const kUnknownTypeHint: i32 = 11;
}

pub type PropertyKind = i32;
pub mod property_kind {
    pub const kSingle: i32 = 0;
    pub const kArrayOfKnownSize: i32 = 1;
    pub const kArrayOfUnknownSizeDueToInvalidMemory: i32 = 2;
    pub const kArrayOfUnknownSizeDueToValidButInaccessibleMemory: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyBase {
    pub name: *const i8,
    /// Statically-determined type, such as from .tq definition. Can be an empty
    /// string if this property is itself a Torque-defined struct; in that case use
    /// |struct_fields| instead. This type should be treated as if it were used in
    /// the v8::internal namespace; that is, type "X::Y" can mean any of the
    /// following, in order of decreasing preference:
    /// - v8::internal::X::Y
    /// - v8::X::Y
    /// - X::Y
    pub type_: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StructProperty {
    pub base: PropertyBase,
    /// The offset from the beginning of the struct to this field.
    pub offset: usize,
    /// The number of bits that are present, if this value is a bitfield. Zero
    /// indicates that this value is not a bitfield (the full value is stored).
    pub num_bits: u8,
    /// The number of bits by which this value has been left-shifted for storage as
    /// a bitfield.
    pub shift_bits: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectProperty {
    pub base: PropertyBase,
    /// The address where the property value can be found in the debuggee's address
    /// space, or the address of the first value for an array.
    pub address: usize,
    /// If kind indicates an array of unknown size, num_values will be 0 and debug
    /// tools should display this property as a raw pointer. Note that there is a
    /// semantic difference between num_values=1 and kind=kSingle (normal property)
    /// versus num_values=1 and kind=kArrayOfKnownSize (one-element array).
    pub num_values: usize,
    /// The number of bytes occupied by a single instance of the value type for
    /// this property. This can also be used as the array stride because arrays are
    /// tightly packed like in C.
    pub size: usize,
    /// If the property is a struct made up of several pieces of data packed
    /// together, then the |struct_fields| array contains descriptions of those
    /// fields.
    pub num_struct_fields: usize,
    pub struct_fields: *mut *mut StructProperty,
    pub kind: PropertyKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPropertiesResult {
    pub type_check_result: TypeCheckResult,
    pub brief: *const i8,
    /// Runtime type of the object.
    pub type_: *const i8,
    pub num_properties: usize,
    pub properties: *mut *mut ObjectProperty,
    /// If not all relevant memory is available, GetObjectProperties may respond
    /// with a technically correct but uninteresting type such as HeapObject, and
    /// use other heuristics to make reasonable guesses about what specific type
    /// the object actually is. You may request data about the same object again
    /// using any of these guesses as the type hint, but the results should be
    /// formatted to the user in a way that clearly indicates that they're only
    /// guesses.
    pub num_guessed_types: usize,
    pub guessed_types: *mut *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StackFrameResult {
    pub num_properties: usize,
    pub properties: *mut *mut ObjectProperty,
}

/// Additional data that can help GetObjectProperties to be more accurate. Any
/// fields you don't know can be set to zero and this library will do the best it
/// can with the information available.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapAddresses {
    /// Beginning of allocated space for various kinds of data. These can help us
    /// to detect certain common objects that are placed in memory during startup.
    /// These values might be provided via name-value pairs in CrashPad dumps.
    /// Otherwise, they can be obtained as follows:
    /// 1. Get the Isolate pointer for the current thread. It might be somewhere on
    ///    the stack, or it might be accessible from thread-local storage with the
    ///    key stored in v8::internal::Isolate::isolate_key_.
    /// 2. Get isolate->heap_.map_space_->memory_chunk_list_.front_ and similar for
    ///    old_space_ and read_only_space_. If those aren't available, set isolate,
    ///    and the debug helper will read them from the roots table.
    pub map_space_first_page: usize,
    pub old_space_first_page: usize,
    pub read_only_space_first_page: usize,
    /// Any valid heap pointer address. On platforms where pointer compression is
    /// enabled, this can allow us to get data from compressed pointers even if the
    /// other data above is not provided.
    pub any_heap_pointer: usize,
    /// A pointer to the static array
    /// v8::internal::MemoryChunk::metadata_pointer_table_.
    pub metadata_pointer_table: usize,
    /// The offset of the heap_ member within the Isolate class. This is needed
    /// because the offset can vary between builds due to compilation differences.
    /// Should be obtained from debug symbols (PDB, DWARF, etc.) in the debugger.
    /// If zero, the library will attempt to use Isolate::FromHeap() which may
    /// fail if the offset differs between the debugger build and target build.
    pub isolate_heap_member_offset: usize,
    /// The Isolate, if available. This allows the helper to locate the heap spaces
    /// from the roots table when they cannot be derived from a pointer compression
    /// cage.
    pub isolate: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperObjectPropertiesResultDeleter {
    pub _empty: u8,
}

impl DebugHelperObjectPropertiesResultDeleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, ptr: *mut ObjectPropertiesResult) {
        _v8_debug_helper_Free_ObjectPropertiesResult(ptr);
    }
}

/// Get information about the given object pointer, which could be:
/// - A tagged pointer, strong or weak
/// - A cleared weak pointer
/// - A compressed tagged pointer, zero-extended to 64 bits
/// - A tagged small integer
/// The type hint is only used if the object's Map is missing or corrupt. It
/// should be the fully-qualified name of a class that inherits from
/// v8::internal::Object.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn GetObjectProperties(
    object: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
    heap_addresses: *const HeapAddresses,
    type_hint: *const i8,
) -> __Cr_unique_ptr_3dab3<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter> {
    __Cr_unique_ptr_3dab3::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::new_165(
        _v8_debug_helper_GetObjectProperties(object, memory_accessor, heap_addresses, type_hint),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperStackFrameResultDeleter {
    pub _empty: u8,
}

impl DebugHelperStackFrameResultDeleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, ptr: *mut StackFrameResult) { _v8_debug_helper_Free_StackFrameResult(ptr); }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn GetStackFrame(
    frame_pointer: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> MemoryAccessResult>,
) -> __Cr_unique_ptr_3dab3<StackFrameResult, DebugHelperStackFrameResultDeleter> {
    __Cr_unique_ptr_3dab3::<StackFrameResult, DebugHelperStackFrameResultDeleter>::new_165(
        _v8_debug_helper_GetStackFrame(frame_pointer, memory_accessor),
    )
}
