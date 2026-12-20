// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName, NameProvider_vtable};
use crate::src::inspector::v8_console::TaskInfo;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;

// Provides constexpr c-string storage for a name of fixed |Size| characters.
// Automatically appends terminating 0 byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_23 {
    pub name: [i8; 24],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_33 {
    pub name: [i8; 34],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_37 {
    pub name: [i8; 38],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_43 {
    pub name: [i8; 44],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_47 {
    pub name: [i8; 48],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_50 {
    pub name: [i8; 51],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer_51 {
    pub name: [i8; 52],
}

pub unsafe fn GetTypename_GCedBuffer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedBuffer_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CppGCManagedWrapper() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CppGCManagedWrapper_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_EmbedderDataSlotWrapper() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_EmbedderDataSlotWrapper_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ExternalStringResourceWrapper() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ExternalStringResourceWrapper_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_ChannelWrapper() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_ChannelWrapper_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_CommandLineAPIData() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_CommandLineAPIData_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Data() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Data_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_V8Console() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_V8Console_buffer.p()).name as *const i8
}

// NameBuffer is an indirection that is needed to make sure that only a
// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_GCedBuffer_buffer: rt::Const<NameBuffer_47> =
    rt::Const::new(NameBuffer_47 { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedBuffer") });

pub static GetTypename_EmbedderDataSlotWrapper_buffer: rt::Const<NameBuffer_37> =
    rt::Const::new(NameBuffer_37 { name: rt::chars(b"v8::internal::EmbedderDataSlotWrapper") });

pub static GetTypename_Data_buffer: rt::Const<NameBuffer_50> =
    rt::Const::new(NameBuffer_50 { name: rt::chars(b"v8_inspector::V8Console::CommandLineAPIScope::Data") });

pub static GetTypename_V8Console_buffer: rt::Const<NameBuffer_23> =
    rt::Const::new(NameBuffer_23 { name: rt::chars(b"v8_inspector::V8Console") });

pub static GetTypename_ExternalStringResourceWrapper_buffer: rt::Const<NameBuffer_43> =
    rt::Const::new(NameBuffer_43 { name: rt::chars(b"v8::internal::ExternalStringResourceWrapper") });

pub static GetTypename_CommandLineAPIData_buffer: rt::Const<NameBuffer_43> =
    rt::Const::new(NameBuffer_43 { name: rt::chars(b"v8_inspector::V8Console::CommandLineAPIData") });

pub static GetTypename_ChannelWrapper_buffer: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"v8_inspector::(anonymous namespace)::ChannelWrapper") });

pub static GetTypename_CppGCManagedWrapper_buffer: rt::Const<NameBuffer_33> =
    rt::Const::new(NameBuffer_33 { name: rt::chars(b"v8::internal::CppGCManagedWrapper") });

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapObjectName {
    pub value: *const i8,
    pub name_was_hidden: bool,
}

pub type HeapObjectNameForUnnamedObject = u8;
pub mod heap_object_name_for_unnamed_object {
    pub const kUseClassNameIfSupported: u8 = 0;
    pub const kUseHiddenName: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTraitBase {
    pub _empty: u8,
}

// Trait that specifies how the garbage collector retrieves the name for a
// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CppGCManagedWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_EmbedderDataSlotWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ExternalStringResourceWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_MicrotaskQueue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_WasmMemoryMapDescriptor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_ChannelWrapper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_TaskInfo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_CommandLineAPIData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Data {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_V8Console {
    pub _empty: u8,
}

impl NameTrait_GCedBuffer {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_CppGCManagedWrapper {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_EmbedderDataSlotWrapper {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_MicrotaskQueue {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait_WasmMemoryMapDescriptor {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(&raw const (*(obj as *const WasmMemoryMapDescriptor)).base.base, name_retrieval_mode)
    }
}

impl NameTrait_ChannelWrapper {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_TaskInfo {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(&raw const (*(obj as *const TaskInfo)).base.base, name_retrieval_mode)
    }
}

impl NameTrait_CommandLineAPIData {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Data {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_V8Console {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_MicrotaskQueue {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_WasmMemoryMapDescriptor {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_TaskInfo {
    #[inline]
    pub unsafe fn GetNameFor(name_provider: *const NameProvider, p2: HeapObjectNameForUnnamedObject) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }
}

impl NameTrait_GCedBuffer {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedBuffer(), name_was_hidden: false }
    }
}

impl NameTrait_CppGCManagedWrapper {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CppGCManagedWrapper(), name_was_hidden: false }
    }
}

impl NameTrait_EmbedderDataSlotWrapper {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EmbedderDataSlotWrapper(), name_was_hidden: false }
    }
}

impl NameTrait_ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExternalStringResourceWrapper(), name_was_hidden: false }
    }
}

impl NameTrait_ChannelWrapper {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ChannelWrapper(), name_was_hidden: false }
    }
}

impl NameTrait_CommandLineAPIData {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CommandLineAPIData(), name_was_hidden: false }
    }
}

impl NameTrait_Data {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Data(), name_was_hidden: false }
    }
}

impl NameTrait_V8Console {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_V8Console(), name_was_hidden: false }
    }
}
