// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/debug_helper/debug-helper.h

use crate::lib::memory::unique_ptr;
use crate::src::bigint::bigint::Call;
use crate::tools::debug_helper::get_object_properties::{
    _v8_debug_helper_free_object_properties_result, _v8_debug_helper_free_stack_frame_result,
    _v8_debug_helper_get_object_properties, _v8_debug_helper_get_stack_frame,
};

// This file defines the public interface to v8_debug_helper.

/// Possible results when attempting to fetch memory from the debuggee.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryAccessResult {
    Ok,
    AddressNotValid,
    /// Possible in incomplete dump.
    AddressValidButInaccessible,
}

impl MemoryAccessResult {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn memory_access_result(number: i32) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Information about how this tool discovered the type of the object.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeCheckResult {
    /// Success cases:
    Smi,
    WeakRef,
    UsedMap,
    KnownMapPointer,
    UsedTypeHint,
    /// Failure cases:
    /// Caller must provide the heap range somehow.
    UnableToDecompress,
    ObjectPointerInvalid,
    /// Possible in incomplete dump.
    ObjectPointerValidButInaccessible,
    MapPointerInvalid,
    /// Possible in incomplete dump.
    MapPointerValidButInaccessible,
    UnknownInstanceType,
    UnknownTypeHint,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyKind {
    Single,
    ArrayOfKnownSize,
    ArrayOfUnknownSizeDueToInvalidMemory,
    ArrayOfUnknownSizeDueToValidButInaccessibleMemory,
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
    /// versus num_values=1 and kind=ArrayOfKnownSize (one-element array).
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
    /// If not all relevant memory is available, get_object_properties may respond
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

/// Additional data that can help get_object_properties to be more accurate. Any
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
    ///    key stored in v8::internal::Isolate::isolate_key.
    /// 2. Get isolate->heap_.map_space_->memory_chunk_list_.front_ and similar for
    ///    old_space and read_only_space. If those aren't available, set isolate,
    ///    and the debug helper will read them from the roots table.
    pub map_space_first_page: usize,
    pub old_space_first_page: usize,
    pub read_only_space_first_page: usize,
    /// Any valid heap pointer address. On platforms where pointer compression is
    /// enabled, this can allow us to get data from compressed pointers even if the
    /// other data above is not provided.
    pub any_heap_pointer: usize,
    /// A pointer to the static array
    /// v8::internal::MemoryChunk::metadata_pointer_table.
    pub metadata_pointer_table: usize,
    /// The offset of the heap member within the Isolate class. This is needed
    /// because the offset can vary between builds due to compilation differences.
    /// Should be obtained from debug symbols (PDB, DWARF, etc.) in the debugger.
    /// If zero, the library will attempt to use Isolate::from_heap() which may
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
        _v8_debug_helper_free_object_properties_result(ptr);
    }
}

impl Call<ObjectPropertiesResult> for DebugHelperObjectPropertiesResultDeleter {
    #[inline(always)]
    unsafe fn call(this: *mut Self, ptr: *mut ObjectPropertiesResult) {
        DebugHelperObjectPropertiesResultDeleter::call(this, ptr)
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
pub unsafe fn get_object_properties(
    object: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
    heap_addresses: *const HeapAddresses,
    type_hint: *const i8,
) -> unique_ptr<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter> {
    unique_ptr::<ObjectPropertiesResult, DebugHelperObjectPropertiesResultDeleter>::with_p(
        _v8_debug_helper_get_object_properties(object, memory_accessor, heap_addresses, type_hint),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebugHelperStackFrameResultDeleter {
    pub _empty: u8,
}

impl DebugHelperStackFrameResultDeleter {
    #[inline]
    pub unsafe fn call(this: *mut Self, ptr: *mut StackFrameResult) { _v8_debug_helper_free_stack_frame_result(ptr); }
}

impl Call<StackFrameResult> for DebugHelperStackFrameResultDeleter {
    #[inline(always)]
    unsafe fn call(this: *mut Self, ptr: *mut StackFrameResult) { DebugHelperStackFrameResultDeleter::call(this, ptr) }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn get_stack_frame(
    frame_pointer: usize,
    memory_accessor: Option<unsafe fn(usize, *mut rt::c_void, usize) -> i32>,
) -> unique_ptr<StackFrameResult, DebugHelperStackFrameResultDeleter> {
    unique_ptr::<StackFrameResult, DebugHelperStackFrameResultDeleter>::with_p(_v8_debug_helper_get_stack_frame(
        frame_pointer,
        memory_accessor,
    ))
}
