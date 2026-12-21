// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-tag.h

use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

pub type WrappableCppHeapPointerTag = u16;
pub mod wrappable_cpp_heap_pointer_tag {
    pub const FIRST: u16 = super::cpp_heap_pointer_tag::FIRST_V8_INTERNAL_WRAPPABLE_TAG;
    /// Repeat kFirst so the first macro entry gets value kFirst.
    pub const BEFORE_FIRST: u16 = FIRST - 1;
    pub const TAG_FOR_TESTING: u16 = BEFORE_FIRST + 1;
    pub const INSPECTOR_TASK_INFO_TAG: u16 = TAG_FOR_TESTING + 1;
    pub const WASM_MEMORY_MAP_DESCRIPTOR_TAG: u16 = INSPECTOR_TASK_INFO_TAG + 1;
    pub const LAST: u16 = WASM_MEMORY_MAP_DESCRIPTOR_TAG + 1;
}

const _: () = assert!(
    wrappable_cpp_heap_pointer_tag::LAST as i32 - 1 <= cpp_heap_pointer_tag::LAST_V8_INTERNAL_WRAPPABLE_TAG as i32,
    "WrappableCppHeapPointerTag exceeds kV8InternalWrappableTagRange"
);

pub const TAG_FOR_TESTING: CppHeapPointerTag = wrappable_cpp_heap_pointer_tag::TAG_FOR_TESTING;

pub type NonWrappableCppHeapPointerTag = u16;
pub mod non_wrappable_cpp_heap_pointer_tag {
    pub const FIRST: u16 = super::cpp_heap_pointer_tag::FIRST_V8_INTERNAL_NON_WRAPPABLE_TAG;
    pub const BEFORE_FIRST: u16 = FIRST - 1;
    pub const MICROTASK_QUEUE_TAG: u16 = BEFORE_FIRST + 1;
    pub const CPP_GC_MANAGED_TAG: u16 = MICROTASK_QUEUE_TAG + 1;
    pub const EMBEDDER_DATA_SLOT_TAG: u16 = CPP_GC_MANAGED_TAG + 1;
    pub const EXTERNAL_STRING_RESOURCE_TAG: u16 = EMBEDDER_DATA_SLOT_TAG + 1;
    pub const INSPECTOR_V8_CONSOLE_TAG: u16 = EXTERNAL_STRING_RESOURCE_TAG + 1;
    pub const INSPECTOR_COMMAND_LINE_API_DATA_TAG: u16 = INSPECTOR_V8_CONSOLE_TAG + 1;
    pub const INSPECTOR_COMMAND_LINE_API_SCOPE_DATA_TAG: u16 = INSPECTOR_COMMAND_LINE_API_DATA_TAG + 1;
    pub const LAST: u16 = INSPECTOR_COMMAND_LINE_API_SCOPE_DATA_TAG + 1;
}

const _: () = assert!(
    non_wrappable_cpp_heap_pointer_tag::LAST as i32 - 1
        <= cpp_heap_pointer_tag::LAST_V8_INTERNAL_NON_WRAPPABLE_TAG as i32,
    "NonWrappableCppHeapPointerTag exceeds kV8InternalNonWrappableTagRange"
);

pub const CPP_GC_MANAGED_TAG: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::CPP_GC_MANAGED_TAG;

pub const EMBEDDER_DATA_SLOT_TAG: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::EMBEDDER_DATA_SLOT_TAG;

pub const EXTERNAL_STRING_RESOURCE_TAG: CppHeapPointerTag =
    non_wrappable_cpp_heap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG;

pub const INSPECTOR_COMMAND_LINE_API_DATA_TAG: CppHeapPointerTag =
    non_wrappable_cpp_heap_pointer_tag::INSPECTOR_COMMAND_LINE_API_DATA_TAG;

pub const INSPECTOR_COMMAND_LINE_API_SCOPE_DATA_TAG: CppHeapPointerTag =
    non_wrappable_cpp_heap_pointer_tag::INSPECTOR_COMMAND_LINE_API_SCOPE_DATA_TAG;

pub const INSPECTOR_V8_CONSOLE_TAG: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::INSPECTOR_V8_CONSOLE_TAG;

pub const MICROTASK_QUEUE_TAG: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::MICROTASK_QUEUE_TAG;

// The external string resource tag is also part of the public API, as the
// inline fast paths in include/v8-primitive.h need it.
const _: () = assert!(EXTERNAL_STRING_RESOURCE_TAG == cpp_heap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG);
