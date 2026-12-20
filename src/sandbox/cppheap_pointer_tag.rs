// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/cppheap-pointer-tag.h

use crate::include::v8_sandbox::CppHeapPointerTag;

pub type WrappableCppHeapPointerTag = u16;
pub mod wrappable_cpp_heap_pointer_tag {
    pub const kFirst: u16 = 28416;
    /// Repeat kFirst so the first macro entry gets value kFirst.
    pub const kBeforeFirst: u16 = (kFirst as i32 - 1) as u16;
    pub const kTagForTesting: u16 = 28416;
    pub const kInspectorTaskInfoTag: u16 = 28417;
    pub const kWasmMemoryMapDescriptorTag: u16 = 28418;
    pub const kLast: u16 = 28419;
}

pub const kTagForTesting: CppHeapPointerTag = wrappable_cpp_heap_pointer_tag::kTagForTesting;

pub type NonWrappableCppHeapPointerTag = u16;
pub mod non_wrappable_cpp_heap_pointer_tag {
    pub const kFirst: u16 = 28672;
    pub const kBeforeFirst: u16 = (kFirst as i32 - 1) as u16;
    pub const kMicrotaskQueueTag: u16 = 28672;
    pub const kCppGCManagedTag: u16 = 28673;
    pub const kEmbedderDataSlotTag: u16 = 28674;
    pub const kExternalStringResourceTag: u16 = 28675;
    pub const kInspectorV8ConsoleTag: u16 = 28676;
    pub const kInspectorCommandLineAPIDataTag: u16 = 28677;
    pub const kInspectorCommandLineAPIScopeDataTag: u16 = 28678;
    pub const kLast: u16 = 28679;
}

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
