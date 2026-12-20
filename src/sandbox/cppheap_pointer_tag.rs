// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-tag.h

use crate::include::v8_sandbox::{CppHeapPointerTag, cpp_heap_pointer_tag};

pub type WrappableCppHeapPointerTag = u16;
pub mod wrappable_cpp_heap_pointer_tag {
    pub const kFirst: u16 = 28416;
    /// Repeat kFirst so the first macro entry gets value kFirst.
    pub const kBeforeFirst: u16 = kFirst.wrapping_sub(1);
    pub const kTagForTesting: u16 = kBeforeFirst + 1;
    pub const kInspectorTaskInfoTag: u16 = kTagForTesting + 1;
    pub const kWasmMemoryMapDescriptorTag: u16 = kInspectorTaskInfoTag + 1;
    pub const kLast: u16 = kWasmMemoryMapDescriptorTag + 1;
}

const _: () = assert!(
    wrappable_cpp_heap_pointer_tag::kLast as i32 - 1 <= cpp_heap_pointer_tag::kLastV8InternalWrappableTag as i32,
    "WrappableCppHeapPointerTag exceeds kV8InternalWrappableTagRange"
);

pub const kTagForTesting: CppHeapPointerTag = wrappable_cpp_heap_pointer_tag::kTagForTesting;

pub type NonWrappableCppHeapPointerTag = u16;
pub mod non_wrappable_cpp_heap_pointer_tag {
    pub const kFirst: u16 = 28672;
    pub const kBeforeFirst: u16 = kFirst.wrapping_sub(1);
    pub const kMicrotaskQueueTag: u16 = kBeforeFirst + 1;
    pub const kCppGCManagedTag: u16 = kMicrotaskQueueTag + 1;
    pub const kEmbedderDataSlotTag: u16 = kCppGCManagedTag + 1;
    pub const kExternalStringResourceTag: u16 = kEmbedderDataSlotTag + 1;
    pub const kInspectorV8ConsoleTag: u16 = kExternalStringResourceTag + 1;
    pub const kInspectorCommandLineAPIDataTag: u16 = kInspectorV8ConsoleTag + 1;
    pub const kInspectorCommandLineAPIScopeDataTag: u16 = kInspectorCommandLineAPIDataTag + 1;
    pub const kLast: u16 = kInspectorCommandLineAPIScopeDataTag + 1;
}

const _: () = assert!(
    non_wrappable_cpp_heap_pointer_tag::kLast as i32 - 1 <= cpp_heap_pointer_tag::kLastV8InternalNonWrappableTag as i32,
    "NonWrappableCppHeapPointerTag exceeds kV8InternalNonWrappableTagRange"
);

pub const kCppGCManagedTag: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::kCppGCManagedTag;

pub const kEmbedderDataSlotTag: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::kEmbedderDataSlotTag;

pub const kExternalStringResourceTag: CppHeapPointerTag =
    non_wrappable_cpp_heap_pointer_tag::kExternalStringResourceTag;

pub const kInspectorCommandLineAPIDataTag: CppHeapPointerTag =
    non_wrappable_cpp_heap_pointer_tag::kInspectorCommandLineAPIDataTag;

pub const kInspectorCommandLineAPIScopeDataTag: CppHeapPointerTag =
    non_wrappable_cpp_heap_pointer_tag::kInspectorCommandLineAPIScopeDataTag;

pub const kInspectorV8ConsoleTag: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::kInspectorV8ConsoleTag;

pub const kMicrotaskQueueTag: CppHeapPointerTag = non_wrappable_cpp_heap_pointer_tag::kMicrotaskQueueTag;

// The external string resource tag is also part of the public API, as the
// inline fast paths in include/v8-primitive.h need it.
const _: () = assert!(kExternalStringResourceTag == cpp_heap_pointer_tag::kExternalStringResourceTag);
