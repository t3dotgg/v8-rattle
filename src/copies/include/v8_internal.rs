// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::include::v8_array_buffer::{ArrayBuffer, ArrayBufferBase, ArrayBufferView, DataView, SharedArrayBuffer};
use crate::include::v8_container::{Array, Map, Set};
use crate::include::v8_context::Context;
use crate::include::v8_cpp_heap_external::CppHeapExternal;
use crate::include::v8_data::{Data, FixedArray};
use crate::include::v8_date::Date;
use crate::include::v8_debug::{StackFrame, StackTrace};
use crate::include::v8_external::External;
use crate::include::v8_function::Function;
use crate::include::v8_internal::{
    ExternalPointerTag, HandleHelper, Internals, PlatformSmiTagging, ValueHelper, ValueHelper_kEmpty, kHeapObjectTag,
};
use crate::include::v8_local_handle::{Local_Array, Local_Context, Local_Object, Local_Promise, Local_String_, Local_Value};
use crate::include::v8_message::Message;
use crate::include::v8_object::{Object, Private};
use crate::include::v8_persistent_handle::PersistentBase_Context;
use crate::include::v8_primitive::{
    BigInt, Boolean, Int32, Integer, Name, Number, Primitive, PrimitiveArray, String_, Symbol, Uint32,
};
use crate::include::v8_primitive_object::{BigIntObject, BooleanObject, NumberObject, StringObject, SymbolObject};
use crate::include::v8_promise::{Promise, Promise_Resolver};
use crate::include::v8_proxy::Proxy;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_sandbox::CppHeapPointerTag;
use crate::include::v8_script::{Module, ModuleRequest, Script, UnboundModuleScript, UnboundScript};
use crate::include::v8_template::{FunctionTemplate, ObjectTemplate, Signature};
use crate::include::v8_typed_array::{TypedArray, Uint8Array};
use crate::include::v8_value::Value;
use crate::include::v8_wasm::{WasmMemoryObject, WasmModuleObject};
use crate::lib::__optional::optional::optional_usize;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_2a69, __wrap_iter_347a, __wrap_iter_54a0, __wrap_iter_796c, __wrap_iter_85e0,
    __wrap_iter_DirectHandleUnchecked_Map_ptr, __wrap_iter_LocalUnchecked_Array_ptr,
    __wrap_iter_LocalUnchecked_Object_ptr, __wrap_iter_d9c0, __wrap_iter_ea8d, op_eq___wrap_iter_2a69_ref,
    op_eq___wrap_iter_347a_ref, op_eq___wrap_iter_54a0_ref, op_eq___wrap_iter_796c_ref, op_eq___wrap_iter_85e0_ref,
    op_eq___wrap_iter_DirectHandleUnchecked_Map_ptr_ref, op_eq___wrap_iter_LocalUnchecked_Array_ptr_ref,
    op_eq___wrap_iter_LocalUnchecked_Object_ptr_ref, op_eq___wrap_iter_d9c0_ref, op_eq___wrap_iter_ea8d_ref,
};
use crate::src::debug::debug_interface::{
    AccessorPair, EphemeronTable, GeneratorObject, ScriptSource, WasmScript, WasmValueObject,
};
use crate::src::handles::handles::{
    DirectHandleUnchecked_JSAny, DirectHandleUnchecked_JSGeneratorObject, DirectHandle_AccessorPair,
    DirectHandle_FeedbackVector, DirectHandle_HeapObject, DirectHandle_JSAny, DirectHandle_JSGeneratorObject,
    DirectHandle_JSMessageObject, DirectHandle_JSReceiver, DirectHandle_Map, DirectHandle_SourceTextModule,
    DirectHandle_WasmModuleObject,
};
use crate::src::sandbox::trusted_pointer_tag::TrustedPointerTag;

impl PlatformSmiTagging {
    #[inline(always)]
    pub unsafe fn IsValidSmi_i32(value: i32) -> bool {
        // Is value in range [kSmiMinValue, kSmiMaxValue].
        // Use unsigned operations in order to avoid undefined behaviour in case of
        // signed integer overflow.
        (value as usize).wrapping_sub(Self::kSmiMinValue as usize)
            <= (Self::kSmiMaxValue as usize).wrapping_sub(Self::kSmiMinValue as usize)
    }

    #[inline(always)]
    pub unsafe fn IsValidSmi_u32(value: u32) -> bool { value as usize <= Self::kSmiMaxValue as usize }
}

// Generic tag range struct to represent ranges of type tags.
//
// When referencing external objects via pointer tables, type tags are
// frequently necessary to guarantee type safety for the external objects. When
// support for subtyping is necessary, range-based type checks are used in
// which all subtypes of a given supertype use contiguous tags. This struct can
// then be used to represent such a type range.
//
// As an example, consider the following type hierarchy:
//
//   A
//   +-- B
//   |   +-- C
//   |   +-- D
// .  |
//   +-- E
//
//   F
//
// A potential type id assignment for range-based type checks is
// {A: 0, B: 1, C: 2, D: 3, E: 4, F: 5}. With that, the type check for type A
// would check for the range [A, E], while the check for B would check range
// [B, D], and for F it would simply check [F, F].
//
// In addition, there is an option for performance tweaks: if the size of the
// type range corresponding to a supertype is a power of two and starts at a
// power of two (e.g. [0x100, 0x13f]), then the compiler can often optimize
// the type check to use even fewer instructions (essentially replace a AND +
// SUB with a single AND).
//
// Tag ranges can also to a limited degree be used for union types. For
// example, with the type graph as above, it would be possible to specify a
// Union(D, E, F) as the tag range [D, F]. However, this only works as long as
// the (otherwise independent) types that form the union have adjacent tags.
//
//
// There are broadly speaking two options for performing the type check when
// given the expected type range and the actual tag of the entry.
//
// The first option is to simply have the equivalent of
//
//     CHECK(expected_tag_range.Contains(actual_tag))
//
// This is nice and simple, and friendly to both the branch-predictor and the
// user/developer as it produces clear error messages. However, this approach
// may result in quite a bit of code being generated, for example for calling
// RuntimeAbort from generated code or similar.
//
// The second option is to generate code such as
//
//     if (!expected_tag_range.Contains(actual_tag)) return nullptr;
//
// With this, we are also guaranteed to crash safely when the returned pointer
// is used, but this may result in significantly less code being generated, for
// example because the compiler can implement this with a single conditional
// select in combination with the zero register (e.g. on Arm).
//
// The choice of which approach to use therefore depends on the use case, the
// performance and code size constraints, and the importance of debuggability.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CppHeapPointerTagRange {
    // Internally we represent tag ranges as closed ranges [first, last].
    pub first: CppHeapPointerTag,
    pub last: CppHeapPointerTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalPointerTagRange {
    // Internally we represent tag ranges as closed ranges [first, last].
    pub first: ExternalPointerTag,
    pub last: ExternalPointerTag,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrustedPointerTagRange {
    // Internally we represent tag ranges as closed ranges [first, last].
    pub first: TrustedPointerTag,
    pub last: TrustedPointerTag,
}

impl CppHeapPointerTagRange {
    // Construct the inclusive tag range [first, last].
    #[inline]
    pub unsafe fn new_CppHeapPointerTag(first: CppHeapPointerTag, last: CppHeapPointerTag) -> Self {
        Self { first, last }
    }
}

impl ExternalPointerTagRange {
    #[inline]
    pub unsafe fn new_ExternalPointerTag(first: ExternalPointerTag, last: ExternalPointerTag) -> Self {
        Self { first, last }
    }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn new_TrustedPointerTag(first: TrustedPointerTag, last: TrustedPointerTag) -> Self {
        Self { first, last }
    }
}

impl CppHeapPointerTagRange {
    // Construct a tag range consisting of a single tag.
    //
    // A single tag is always implicitly convertible to a tag range. This greatly
    // increases readability as most of the time, the exact tag of a field is
    // known and so no tag range needs to explicitly be created for it.
    #[inline]
    pub unsafe fn new(tag: CppHeapPointerTag) -> Self { Self { first: tag, last: tag } }
}

impl ExternalPointerTagRange {
    #[inline]
    pub unsafe fn new(tag: ExternalPointerTag) -> Self { Self { first: tag, last: tag } }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn new(tag: TrustedPointerTag) -> Self { Self { first: tag, last: tag } }
}

impl ExternalPointerTagRange {
    // A tag range is considered empty if it only contains the null tag.
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.first == 0 && self.last == 0 }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.first == 0 && self.last == 0 }
}

impl ExternalPointerTagRange {
    #[inline]
    pub unsafe fn Size(self) -> usize {
        if self.IsEmpty() { 0 } else { (self.last as i32).wrapping_sub(self.first as i32).wrapping_add(1) as usize }
    }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn Size(self) -> usize {
        if self.IsEmpty() { 0 } else { (self.last as i32).wrapping_sub(self.first as i32).wrapping_add(1) as usize }
    }
}

impl CppHeapPointerTagRange {
    #[inline]
    pub unsafe fn Contains(self, tag: CppHeapPointerTag) -> bool {
        // Need to perform the math with uint32_t. Otherwise, the uint16_ts would
        // be promoted to (signed) int, allowing the compiler to (wrongly) assume
        // that an underflow cannot happen as that would be undefined behavior.
        (tag as u32).wrapping_sub(self.first as u32) <= (self.last as u32).wrapping_sub(self.first as u32)
    }
}

impl ExternalPointerTagRange {
    #[inline]
    pub unsafe fn Contains(self, tag: ExternalPointerTag) -> bool {
        // Need to perform the math with uint32_t. Otherwise, the uint16_ts would
        // be promoted to (signed) int, allowing the compiler to (wrongly) assume
        // that an underflow cannot happen as that would be undefined behavior.
        (tag as u32).wrapping_sub(self.first as u32) <= (self.last as u32).wrapping_sub(self.first as u32)
    }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn Contains(self, tag: TrustedPointerTag) -> bool {
        // Need to perform the math with uint32_t. Otherwise, the uint16_ts would
        // be promoted to (signed) int, allowing the compiler to (wrongly) assume
        // that an underflow cannot happen as that would be undefined behavior.
        (tag as u32).wrapping_sub(self.first as u32) <= (self.last as u32).wrapping_sub(self.first as u32)
    }
}

impl ExternalPointerTagRange {
    #[inline]
    pub unsafe fn Contains_ExternalPointerTagRange(self, tag_range: Self) -> bool {
        tag_range.first >= self.first && tag_range.last <= self.last
    }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn Contains_TrustedPointerTagRange(self, tag_range: Self) -> bool {
        tag_range.first >= self.first && tag_range.last <= self.last
    }
}

impl ExternalPointerTagRange {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.first == other.first && self.last == other.last }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.first == other.first && self.last == other.last }
}

impl ExternalPointerTagRange {
    #[inline]
    pub unsafe fn hash_value(self) -> usize { ((self.first as usize) << 16) | self.last as usize }
}

impl TrustedPointerTagRange {
    #[inline]
    pub unsafe fn hash_value(self) -> usize { ((self.first as usize) << 16) | self.last as usize }
}

impl Internals {
    #[inline(always)]
    pub unsafe fn IntegralToSmi_i32(value: i32) -> usize { Self::AddressToSmi(value as usize) }

    #[inline(always)]
    pub unsafe fn IntegralToSmi_u32(value: u32) -> usize { Self::AddressToSmi(value as usize) }

    #[inline(always)]
    pub unsafe fn IsValidSmi_i32(value: i32) -> bool { PlatformSmiTagging::IsValidSmi_i32(value) }

    #[inline(always)]
    pub unsafe fn IsValidSmi_isize(value: isize) -> bool { PlatformSmiTagging::IsValidSmi(value) }

    #[inline(always)]
    pub unsafe fn IsValidSmi_u32(value: u32) -> bool { PlatformSmiTagging::IsValidSmi_u32(value) }

    #[inline]
    pub unsafe fn TryIntegralToSmi_i32(value: i32) -> optional_usize {
        if PlatformSmiTagging::IsValidSmi_i32(value) {
            return optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(Self::AddressToSmi(value as usize));
        }
        optional_usize::new()
    }

    #[inline]
    pub unsafe fn TryIntegralToSmi_isize(value: isize) -> optional_usize {
        if PlatformSmiTagging::IsValidSmi(value) {
            return optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(Self::AddressToSmi(value as usize));
        }
        optional_usize::new()
    }

    #[inline]
    pub unsafe fn TryIntegralToSmi_u32(value: u32) -> optional_usize {
        if PlatformSmiTagging::IsValidSmi_u32(value) {
            return optional_usize::__Cr_new_usize_0_usize_ref_389_5c79b(Self::AddressToSmi(value as usize));
        }
        optional_usize::new()
    }

    #[inline(always)]
    pub unsafe fn ReadRawField_u32(heap_object_ptr: usize, offset: i32) -> u32 {
        let addr: usize = heap_object_ptr.wrapping_add(offset as usize).wrapping_sub(kHeapObjectTag as usize);
        *(addr as *const u32)
    }

    #[inline(always)]
    pub unsafe fn ReadRawField_u16(heap_object_ptr: usize, offset: i32) -> u16 {
        let addr: usize = heap_object_ptr.wrapping_add(offset as usize).wrapping_sub(kHeapObjectTag as usize);
        *(addr as *const u16)
    }
}

// A class of iterators that wrap some different iterator type.
// If specified, ElementType is the type of element accessed by the wrapper
// iterator; in this case, the actual reference and pointer types of Iterator
// must be convertible to ElementType& and ElementType*, respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_9d12 {
    pub it_: __wrap_iter_54a0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_a9e6 {
    pub it_: __wrap_iter_d9c0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_8a29 {
    pub it_: __wrap_iter_2a69,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_d0b4 {
    pub it_: __wrap_iter_ea8d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_5871 {
    pub it_: __wrap_iter_347a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_c5c2 {
    pub it_: __wrap_iter_DirectHandleUnchecked_Map_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_0165 {
    pub it_: __wrap_iter_85e0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_cab9 {
    pub it_: __wrap_iter_796c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_6f49 {
    pub it_: __wrap_iter_LocalUnchecked_Array_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_6d8a {
    pub it_: __wrap_iter_LocalUnchecked_Object_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_ec79 {
    pub it_: *mut DirectHandleUnchecked_JSGeneratorObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator_79cf {
    pub it_: *mut DirectHandleUnchecked_JSAny,
}

impl WrappedIterator_9d12 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_54a0) -> Self { Self { it_: it } }
}

impl WrappedIterator_a9e6 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_d9c0) -> Self { Self { it_: it } }
}

impl WrappedIterator_8a29 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_2a69) -> Self { Self { it_: it } }
}

impl WrappedIterator_d0b4 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_ea8d) -> Self { Self { it_: it } }
}

impl WrappedIterator_5871 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_347a) -> Self { Self { it_: it } }
}

impl WrappedIterator_c5c2 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_DirectHandleUnchecked_Map_ptr) -> Self { Self { it_: it } }
}

impl WrappedIterator_0165 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_85e0) -> Self { Self { it_: it } }
}

impl WrappedIterator_cab9 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_796c) -> Self { Self { it_: it } }
}

impl WrappedIterator_6f49 {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_LocalUnchecked_Array_ptr) -> Self { Self { it_: it } }
}

impl WrappedIterator_6d8a {
    #[inline]
    pub unsafe fn new(it: __wrap_iter_LocalUnchecked_Object_ptr) -> Self { Self { it_: it } }
}

impl WrappedIterator_ec79 {
    #[inline]
    pub unsafe fn new(it: *mut DirectHandleUnchecked_JSGeneratorObject) -> Self { Self { it_: it } }
}

impl WrappedIterator_79cf {
    #[inline]
    pub unsafe fn new(it: *mut DirectHandleUnchecked_JSAny) -> Self { Self { it_: it } }
}

impl WrappedIterator_9d12 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_AccessorPair {
        self.it_.op_deref() as *mut DirectHandle_AccessorPair
    }
}

impl WrappedIterator_a9e6 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_FeedbackVector {
        self.it_.op_deref() as *mut DirectHandle_FeedbackVector
    }
}

impl WrappedIterator_8a29 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_HeapObject { self.it_.op_deref() as *mut DirectHandle_HeapObject }
}

impl WrappedIterator_d0b4 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_JSMessageObject {
        self.it_.op_deref() as *mut DirectHandle_JSMessageObject
    }
}

impl WrappedIterator_5871 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_JSReceiver { self.it_.op_deref() as *mut DirectHandle_JSReceiver }
}

impl WrappedIterator_c5c2 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_Map { self.it_.op_deref() as *mut DirectHandle_Map }
}

impl WrappedIterator_0165 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_SourceTextModule {
        self.it_.op_deref() as *mut DirectHandle_SourceTextModule
    }
}

impl WrappedIterator_cab9 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_WasmModuleObject {
        self.it_.op_deref() as *mut DirectHandle_WasmModuleObject
    }
}

impl WrappedIterator_6f49 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Local_Array { self.it_.op_deref() as *mut Local_Array }
}

impl WrappedIterator_6d8a {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Local_Object { self.it_.op_deref() as *mut Local_Object }
}

impl WrappedIterator_ec79 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_JSGeneratorObject {
        self.it_ as *mut DirectHandle_JSGeneratorObject
    }
}

impl WrappedIterator_79cf {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DirectHandle_JSAny { self.it_ as *mut DirectHandle_JSAny }
}

impl WrappedIterator_9d12 {
    #[inline]
    pub unsafe fn op_eq_0778(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_54a0_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_a9e6 {
    #[inline]
    pub unsafe fn op_eq_7576(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_d9c0_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_8a29 {
    #[inline]
    pub unsafe fn op_eq_7c24(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_2a69_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_d0b4 {
    #[inline]
    pub unsafe fn op_eq_8d5a(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_ea8d_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_5871 {
    #[inline]
    pub unsafe fn op_eq_d6ca(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_347a_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_c5c2 {
    #[inline]
    pub unsafe fn op_eq_4c91(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_DirectHandleUnchecked_Map_ptr_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_0165 {
    #[inline]
    pub unsafe fn op_eq_0aaf(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_85e0_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_cab9 {
    #[inline]
    pub unsafe fn op_eq_a82c(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_796c_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_6f49 {
    #[inline]
    pub unsafe fn op_eq_528b(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_LocalUnchecked_Array_ptr_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_6d8a {
    #[inline]
    pub unsafe fn op_eq_880d(this: *const Self, other: *const Self) -> bool {
        op_eq___wrap_iter_LocalUnchecked_Object_ptr_ref((*this).it_, *Self::base(other))
    }
}

impl WrappedIterator_79cf {
    #[inline]
    pub unsafe fn op_eq_7cfa(self, other: *const Self) -> bool { self.it_ == *Self::base(other) }
}

impl WrappedIterator_9d12 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_54a0::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_a9e6 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_d9c0::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_8a29 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_2a69::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_d0b4 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_ea8d::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_5871 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_347a::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_c5c2 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_DirectHandleUnchecked_Map_ptr::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_0165 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_85e0::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_cab9 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_796c::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_6f49 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_LocalUnchecked_Array_ptr::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_6d8a {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_LocalUnchecked_Object_ptr::op_inc(&raw mut (*this).it_);
        this
    }
}

impl WrappedIterator_ec79 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).it_ = (*this).it_.add(1);
        this
    }
}

impl WrappedIterator_79cf {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).it_ = (*this).it_.add(1);
        this
    }
}

impl WrappedIterator_ec79 {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::op_inc(this);
        result
    }
}

impl WrappedIterator_9d12 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_54a0 { &raw const (*this).it_ }
}

impl WrappedIterator_a9e6 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_d9c0 { &raw const (*this).it_ }
}

impl WrappedIterator_8a29 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_2a69 { &raw const (*this).it_ }
}

impl WrappedIterator_d0b4 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_ea8d { &raw const (*this).it_ }
}

impl WrappedIterator_5871 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_347a { &raw const (*this).it_ }
}

impl WrappedIterator_c5c2 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_DirectHandleUnchecked_Map_ptr { &raw const (*this).it_ }
}

impl WrappedIterator_0165 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_85e0 { &raw const (*this).it_ }
}

impl WrappedIterator_cab9 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_796c { &raw const (*this).it_ }
}

impl WrappedIterator_6f49 {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_LocalUnchecked_Array_ptr { &raw const (*this).it_ }
}

impl WrappedIterator_6d8a {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const __wrap_iter_LocalUnchecked_Object_ptr { &raw const (*this).it_ }
}

impl WrappedIterator_79cf {
    #[inline]
    pub unsafe fn base(this: *const Self) -> *const *mut DirectHandleUnchecked_JSAny { &raw const (*this).it_ }
}

impl ValueHelper {
    #[inline(always)]
    pub unsafe fn IsEmpty_ArrayBuffer(value: *mut ArrayBuffer) -> bool {
        Self::ValueAsRepr_ArrayBuffer(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Context(value: *mut Context) -> bool {
        Self::ValueAsRepr_Context(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Data(value: *mut Data) -> bool { Self::ValueAsRepr_Data(value) == *ValueHelper_kEmpty.p() }

    #[inline(always)]
    pub unsafe fn IsEmpty_FixedArray(value: *mut FixedArray) -> bool {
        Self::ValueAsRepr_FixedArray(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Function(value: *mut Function) -> bool {
        Self::ValueAsRepr_Function(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_FunctionTemplate(value: *mut FunctionTemplate) -> bool {
        Self::ValueAsRepr_FunctionTemplate(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Message(value: *mut Message) -> bool {
        Self::ValueAsRepr_Message(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Module(value: *mut Module) -> bool {
        Self::ValueAsRepr_Module(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Object(value: *mut Object) -> bool {
        Self::ValueAsRepr_Object(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_ObjectTemplate(value: *mut ObjectTemplate) -> bool {
        Self::ValueAsRepr_ObjectTemplate(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_PrimitiveArray(value: *mut PrimitiveArray) -> bool {
        Self::ValueAsRepr_PrimitiveArray(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Private(value: *mut Private) -> bool {
        Self::ValueAsRepr_Private(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Resolver(value: *mut Promise_Resolver) -> bool {
        Self::ValueAsRepr_Resolver(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Promise(value: *mut Promise) -> bool {
        Self::ValueAsRepr_Promise(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_RegExp(value: *mut RegExp) -> bool {
        Self::ValueAsRepr_RegExp(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn internal_IsEmpty_Script_Script_ptr_1801_ef36f(value: *mut Script) -> bool {
        Self::internal_ValueAsRepr_Script_Script_ptr_1852_b2bbf(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_SharedArrayBuffer(value: *mut SharedArrayBuffer) -> bool {
        Self::ValueAsRepr_SharedArrayBuffer(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_String_(value: *mut String_) -> bool {
        Self::ValueAsRepr_String_(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_Value(value: *mut Value) -> bool { Self::ValueAsRepr_Value(value) == *ValueHelper_kEmpty.p() }

    #[inline(always)]
    pub unsafe fn IsEmpty_WasmMemoryObject(value: *mut WasmMemoryObject) -> bool {
        Self::ValueAsRepr_WasmMemoryObject(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_WasmModuleObject(value: *mut WasmModuleObject) -> bool {
        Self::ValueAsRepr_WasmModuleObject(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_EphemeronTable(value: *mut EphemeronTable) -> bool {
        Self::ValueAsRepr_EphemeronTable(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn internal_IsEmpty_Script_Script_ptr_1801_824f9(
        value: *mut crate::src::debug::debug_interface::Script,
    ) -> bool {
        Self::internal_ValueAsRepr_Script_Script_ptr_1852_d449c(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn IsEmpty_ScriptSource(value: *mut ScriptSource) -> bool {
        Self::ValueAsRepr_ScriptSource(value) == *ValueHelper_kEmpty.p()
    }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_ArrayBuffer(value: *const ArrayBuffer) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Context(value: *const Context) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Data(value: *const Data) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_FixedArray(value: *const FixedArray) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Function(value: *const Function) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_FunctionTemplate(value: *const FunctionTemplate) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Message(value: *const Message) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Module(value: *const Module) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Object(value: *const Object) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_ObjectTemplate(value: *const ObjectTemplate) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_PrimitiveArray(value: *const PrimitiveArray) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Private(value: *const Private) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Resolver(value: *const Promise_Resolver) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Promise(value: *const Promise) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_RegExp(value: *const RegExp) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn internal_ValueAsAddress_Script_Script_ptr_1842_58a85(value: *const Script) -> usize {
        *(value as *const usize)
    }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_SharedArrayBuffer(value: *const SharedArrayBuffer) -> usize {
        *(value as *const usize)
    }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_String_(value: *const String_) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_Value(value: *const Value) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_WasmMemoryObject(value: *const WasmMemoryObject) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_WasmModuleObject(value: *const WasmModuleObject) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_EphemeronTable(value: *const EphemeronTable) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn internal_ValueAsAddress_Script_Script_ptr_1842_49151(
        value: *const crate::src::debug::debug_interface::Script,
    ) -> usize {
        *(value as *const usize)
    }

    #[inline(always)]
    pub unsafe fn ValueAsAddress_ScriptSource(value: *const ScriptSource) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Array_0_usize(slot: *mut usize) -> *mut Array { slot as *mut Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ArrayBuffer_0_usize(slot: *mut usize) -> *mut ArrayBuffer { slot as *mut ArrayBuffer }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ArrayBuffer_1_usize(slot: *mut usize) -> *mut ArrayBuffer { slot as *mut ArrayBuffer }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ArrayBufferBase_0_usize(slot: *mut usize) -> *mut ArrayBufferBase {
        slot as *mut ArrayBufferBase
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ArrayBufferView_0_usize(slot: *mut usize) -> *mut ArrayBufferView {
        slot as *mut ArrayBufferView
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_BigInt_0_usize(slot: *mut usize) -> *mut BigInt { slot as *mut BigInt }

    #[inline(always)]
    pub unsafe fn SlotAsValue_BigIntObject_0_usize(slot: *mut usize) -> *mut BigIntObject { slot as *mut BigIntObject }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Boolean_0_usize(slot: *mut usize) -> *mut Boolean { slot as *mut Boolean }

    #[inline(always)]
    pub unsafe fn SlotAsValue_BooleanObject_0_usize(slot: *mut usize) -> *mut BooleanObject {
        slot as *mut BooleanObject
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Context_0_usize(slot: *mut usize) -> *mut Context { slot as *mut Context }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Context_1_usize(slot: *mut usize) -> *mut Context { slot as *mut Context }

    #[inline(always)]
    pub unsafe fn SlotAsValue_CppHeapExternal_0_usize(slot: *mut usize) -> *mut CppHeapExternal {
        slot as *mut CppHeapExternal
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Data_0_usize(slot: *mut usize) -> *mut Data { slot as *mut Data }

    #[inline(always)]
    pub unsafe fn SlotAsValue_DataView_0_usize(slot: *mut usize) -> *mut DataView { slot as *mut DataView }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Date_0_usize(slot: *mut usize) -> *mut Date { slot as *mut Date }

    #[inline(always)]
    pub unsafe fn SlotAsValue_External_0_usize(slot: *mut usize) -> *mut External { slot as *mut External }

    #[inline(always)]
    pub unsafe fn SlotAsValue_FixedArray_0_usize(slot: *mut usize) -> *mut FixedArray { slot as *mut FixedArray }

    #[inline(always)]
    pub unsafe fn SlotAsValue_FixedArray_1_usize(slot: *mut usize) -> *mut FixedArray { slot as *mut FixedArray }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Function_0_usize(slot: *mut usize) -> *mut Function { slot as *mut Function }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Function_1_usize(slot: *mut usize) -> *mut Function { slot as *mut Function }

    #[inline(always)]
    pub unsafe fn SlotAsValue_FunctionTemplate_0_usize(slot: *mut usize) -> *mut FunctionTemplate {
        slot as *mut FunctionTemplate
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_FunctionTemplate_1_usize(slot: *mut usize) -> *mut FunctionTemplate {
        slot as *mut FunctionTemplate
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Int32_0_usize(slot: *mut usize) -> *mut Int32 { slot as *mut Int32 }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Integer_0_usize(slot: *mut usize) -> *mut Integer { slot as *mut Integer }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Map_0_usize(slot: *mut usize) -> *mut Map { slot as *mut Map }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Message_0_usize(slot: *mut usize) -> *mut Message { slot as *mut Message }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Module_0_usize(slot: *mut usize) -> *mut Module { slot as *mut Module }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Module_1_usize(slot: *mut usize) -> *mut Module { slot as *mut Module }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ModuleRequest_0_usize(slot: *mut usize) -> *mut ModuleRequest {
        slot as *mut ModuleRequest
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Name_0_usize(slot: *mut usize) -> *mut Name { slot as *mut Name }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Number_0_usize(slot: *mut usize) -> *mut Number { slot as *mut Number }

    #[inline(always)]
    pub unsafe fn SlotAsValue_NumberObject_0_usize(slot: *mut usize) -> *mut NumberObject { slot as *mut NumberObject }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Object_0_usize(slot: *mut usize) -> *mut Object { slot as *mut Object }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Object_1_usize(slot: *mut usize) -> *mut Object { slot as *mut Object }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ObjectTemplate_0_usize(slot: *mut usize) -> *mut ObjectTemplate {
        slot as *mut ObjectTemplate
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ObjectTemplate_1_usize(slot: *mut usize) -> *mut ObjectTemplate {
        slot as *mut ObjectTemplate
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Primitive_0_usize(slot: *mut usize) -> *mut Primitive { slot as *mut Primitive }

    #[inline(always)]
    pub unsafe fn SlotAsValue_PrimitiveArray_0_usize(slot: *mut usize) -> *mut PrimitiveArray {
        slot as *mut PrimitiveArray
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_PrimitiveArray_1_usize(slot: *mut usize) -> *mut PrimitiveArray {
        slot as *mut PrimitiveArray
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Private_0_usize(slot: *mut usize) -> *mut Private { slot as *mut Private }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Private_1_usize(slot: *mut usize) -> *mut Private { slot as *mut Private }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Promise_0_usize(slot: *mut usize) -> *mut Promise { slot as *mut Promise }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Promise_1_usize(slot: *mut usize) -> *mut Promise { slot as *mut Promise }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Resolver_0_usize(slot: *mut usize) -> *mut Promise_Resolver {
        slot as *mut Promise_Resolver
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Resolver_1_usize(slot: *mut usize) -> *mut Promise_Resolver {
        slot as *mut Promise_Resolver
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Proxy_0_usize(slot: *mut usize) -> *mut Proxy { slot as *mut Proxy }

    #[inline(always)]
    pub unsafe fn SlotAsValue_RegExp_0_usize(slot: *mut usize) -> *mut RegExp { slot as *mut RegExp }

    #[inline(always)]
    pub unsafe fn SlotAsValue_RegExp_1_usize(slot: *mut usize) -> *mut RegExp { slot as *mut RegExp }

    #[inline(always)]
    pub unsafe fn internal_SlotAsValue_Script_0_usize_usize_ptr_1847_5d2a7(slot: *mut usize) -> *mut Script {
        slot as *mut Script
    }

    #[inline(always)]
    pub unsafe fn internal_SlotAsValue_Script_1_usize_usize_ptr_1847_1e72f(slot: *mut usize) -> *mut Script {
        slot as *mut Script
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Set_0_usize(slot: *mut usize) -> *mut Set { slot as *mut Set }

    #[inline(always)]
    pub unsafe fn SlotAsValue_SharedArrayBuffer_0_usize(slot: *mut usize) -> *mut SharedArrayBuffer {
        slot as *mut SharedArrayBuffer
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Signature_0_usize(slot: *mut usize) -> *mut Signature { slot as *mut Signature }

    #[inline(always)]
    pub unsafe fn SlotAsValue_StackFrame_0_usize(slot: *mut usize) -> *mut StackFrame { slot as *mut StackFrame }

    #[inline(always)]
    pub unsafe fn SlotAsValue_StackTrace_0_usize(slot: *mut usize) -> *mut StackTrace { slot as *mut StackTrace }

    #[inline(always)]
    pub unsafe fn SlotAsValue_String__0_usize(slot: *mut usize) -> *mut String_ { slot as *mut String_ }

    #[inline(always)]
    pub unsafe fn SlotAsValue_String__1_usize(slot: *mut usize) -> *mut String_ { slot as *mut String_ }

    #[inline(always)]
    pub unsafe fn SlotAsValue_StringObject_0_usize(slot: *mut usize) -> *mut StringObject { slot as *mut StringObject }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Symbol_0_usize(slot: *mut usize) -> *mut Symbol { slot as *mut Symbol }

    #[inline(always)]
    pub unsafe fn SlotAsValue_SymbolObject_0_usize(slot: *mut usize) -> *mut SymbolObject { slot as *mut SymbolObject }

    #[inline(always)]
    pub unsafe fn SlotAsValue_TypedArray_0_usize(slot: *mut usize) -> *mut TypedArray { slot as *mut TypedArray }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Uint32_0_usize(slot: *mut usize) -> *mut Uint32 { slot as *mut Uint32 }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Uint8Array_0_usize(slot: *mut usize) -> *mut Uint8Array { slot as *mut Uint8Array }

    #[inline(always)]
    pub unsafe fn SlotAsValue_UnboundModuleScript_0_usize(slot: *mut usize) -> *mut UnboundModuleScript {
        slot as *mut UnboundModuleScript
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_UnboundScript_0_usize(slot: *mut usize) -> *mut UnboundScript {
        slot as *mut UnboundScript
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Value_0_usize(slot: *mut usize) -> *mut Value { slot as *mut Value }

    #[inline(always)]
    pub unsafe fn SlotAsValue_Value_1_usize(slot: *mut usize) -> *mut Value { slot as *mut Value }

    #[inline(always)]
    pub unsafe fn SlotAsValue_WasmMemoryObject_0_usize(slot: *mut usize) -> *mut WasmMemoryObject {
        slot as *mut WasmMemoryObject
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_WasmMemoryObject_1_usize(slot: *mut usize) -> *mut WasmMemoryObject {
        slot as *mut WasmMemoryObject
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_WasmModuleObject_0_usize(slot: *mut usize) -> *mut WasmModuleObject {
        slot as *mut WasmModuleObject
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_AccessorPair_0_usize(slot: *mut usize) -> *mut AccessorPair { slot as *mut AccessorPair }

    #[inline(always)]
    pub unsafe fn SlotAsValue_EphemeronTable_0_usize(slot: *mut usize) -> *mut EphemeronTable {
        slot as *mut EphemeronTable
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_EphemeronTable_1_usize(slot: *mut usize) -> *mut EphemeronTable {
        slot as *mut EphemeronTable
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_GeneratorObject_0_usize(slot: *mut usize) -> *mut GeneratorObject {
        slot as *mut GeneratorObject
    }

    #[inline(always)]
    pub unsafe fn internal_SlotAsValue_Script_0_usize_usize_ptr_1847_51302(
        slot: *mut usize,
    ) -> *mut crate::src::debug::debug_interface::Script {
        slot as *mut crate::src::debug::debug_interface::Script
    }

    #[inline(always)]
    pub unsafe fn internal_SlotAsValue_Script_1_usize_usize_ptr_1847_b99ea(
        slot: *mut usize,
    ) -> *mut crate::src::debug::debug_interface::Script {
        slot as *mut crate::src::debug::debug_interface::Script
    }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ScriptSource_0_usize(slot: *mut usize) -> *mut ScriptSource { slot as *mut ScriptSource }

    #[inline(always)]
    pub unsafe fn SlotAsValue_ScriptSource_1_usize(slot: *mut usize) -> *mut ScriptSource { slot as *mut ScriptSource }

    #[inline(always)]
    pub unsafe fn SlotAsValue_WasmScript_0_usize(slot: *mut usize) -> *mut WasmScript { slot as *mut WasmScript }

    #[inline(always)]
    pub unsafe fn SlotAsValue_WasmValueObject_0_usize(slot: *mut usize) -> *mut WasmValueObject {
        slot as *mut WasmValueObject
    }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_ArrayBuffer(value: *const ArrayBuffer) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Context(value: *const Context) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Data(value: *const Data) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_FixedArray(value: *const FixedArray) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Function(value: *const Function) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_FunctionTemplate(value: *const FunctionTemplate) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Message(value: *const Message) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Module(value: *const Module) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Object(value: *const Object) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_ObjectTemplate(value: *const ObjectTemplate) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_PrimitiveArray(value: *const PrimitiveArray) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Private(value: *const Private) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Resolver(value: *const Promise_Resolver) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Promise(value: *const Promise) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_RegExp(value: *const RegExp) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn internal_ValueAsRepr_Script_Script_ptr_1852_b2bbf(value: *const Script) -> *mut usize {
        value as *mut usize
    }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_SharedArrayBuffer(value: *const SharedArrayBuffer) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_String_(value: *const String_) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_Value(value: *const Value) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_WasmMemoryObject(value: *const WasmMemoryObject) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_WasmModuleObject(value: *const WasmModuleObject) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_EphemeronTable(value: *const EphemeronTable) -> *mut usize { value as *mut usize }

    #[inline(always)]
    pub unsafe fn internal_ValueAsRepr_Script_Script_ptr_1852_d449c(
        value: *const crate::src::debug::debug_interface::Script,
    ) -> *mut usize {
        value as *mut usize
    }

    #[inline(always)]
    pub unsafe fn ValueAsRepr_ScriptSource(value: *const ScriptSource) -> *mut usize { value as *mut usize }
}

impl HandleHelper {
    // *
    // Checks whether two handles are equal.
    // They are equal iff they are both empty or they are both non-empty and the
    // objects to which they refer are physically equal.
    //
    // If both handles refer to JS objects, this is the same as strict equality.
    // For primitives, such as numbers or strings, a `false` return value does not
    // indicate that the values aren't equal in the JavaScript sense.
    // Use `Value::StrictEquals()` to check primitives for equality.
    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Array_Local_Array(lhs: Local_Array, rhs: *const Local_Array) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Context_Local_Context(lhs: Local_Context, rhs: *const Local_Context) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Promise_Local_Promise(lhs: Local_Promise, rhs: *const Local_Promise) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_String__Local_String_(lhs: Local_String_, rhs: *const Local_String_) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_Local_Value_Local_Value(lhs: Local_Value, rhs: *const Local_Value) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[inline(always)]
    pub unsafe fn EqualHandles_a223(lhs: *const PersistentBase_Context, rhs: *const Local_Context) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }
}
