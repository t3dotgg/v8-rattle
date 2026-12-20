// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::name_provider::{NameProvider, NameProvider_kHiddenName, NameProvider_vtable};
use crate::src::codegen::external_reference::GCedBuffer;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{
    TaskInfo, V8Console, V8Console_CommandLineAPIData, V8Console_CommandLineAPIScope_Data,
};
use crate::src::inspector::v8_inspector_impl::ChannelWrapper;
use crate::src::objects::embedder_data_slot::EmbedderDataSlotWrapper;
use crate::src::objects::managed::CppGCManagedWrapper;
use crate::src::objects::string::ExternalStringResourceWrapper;
use crate::src::wasm::wasm_memory_map_descriptor::WasmMemoryMapDescriptor;
#[cfg(feature = "tests")]
use crate::test_::shared::copies::include::cppgc::internal::name_trait::{
    internal_GetTypename_buffer_48_340ae, internal_GetTypename_buffer_48_7590a,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::internal::name_trait::{
    internal_GetTypename_buffer_48_021ad, internal_GetTypename_buffer_48_08ce6, internal_GetTypename_buffer_48_0d4be,
    internal_GetTypename_buffer_48_14861, internal_GetTypename_buffer_48_3cd57, internal_GetTypename_buffer_48_520e8,
    internal_GetTypename_buffer_48_62537, internal_GetTypename_buffer_48_91475, internal_GetTypename_buffer_48_a8aee,
    internal_GetTypename_buffer_48_be027, internal_GetTypename_buffer_48_cf1cf, internal_GetTypename_buffer_48_d872a,
    internal_GetTypename_buffer_48_fe4e4,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{GCedWithInlinedArray, SimpleGCed};

/// Provides constexpr c-string storage for a name of fixed |Size| characters.
/// Automatically appends terminating 0 byte.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameBuffer<const Size: usize, const N: usize> {
    pub name: [i8; N],
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_18e83() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_3cd57.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_a5f13() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_be027.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_309fd() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_a8aee.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_71235() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_cf1cf.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_11553() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_91475.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_2e6f7() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_62537.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_6b853() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_fe4e4.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_4c0e7() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_14861.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_b6a0d() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_08ce6.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_3dfd5() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_021ad.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_82865() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_520e8.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_47b49() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_0d4be.p()).name as *const i8
}

#[cfg(feature = "tests")]
pub unsafe fn internal_GetTypename_36_32f4b() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_7590a.p()).name as *const i8
}

#[cfg(feature = "tests")]
pub unsafe fn internal_GetTypename_36_6db01() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_340ae.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedBuffer() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedBuffer_buffer.p()).name as *const i8
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_GetTypename_36_1ba8d() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*internal_GetTypename_buffer_48_d872a.p()).name as *const i8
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

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_GCedBuffer_buffer: rt::Const<NameBuffer<47, 48>> =
    rt::Const::new(NameBuffer::<47, 48> { name: rt::chars(b"v8::internal::(anonymous namespace)::GCedBuffer") });

pub static GetTypename_EmbedderDataSlotWrapper_buffer: rt::Const<NameBuffer<37, 38>> =
    rt::Const::new(NameBuffer::<37, 38> { name: rt::chars(b"v8::internal::EmbedderDataSlotWrapper") });

pub static GetTypename_Data_buffer: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"v8_inspector::V8Console::CommandLineAPIScope::Data") });

pub static GetTypename_V8Console_buffer: rt::Const<NameBuffer<23, 24>> =
    rt::Const::new(NameBuffer::<23, 24> { name: rt::chars(b"v8_inspector::V8Console") });

pub static GetTypename_ExternalStringResourceWrapper_buffer: rt::Const<NameBuffer<43, 44>> =
    rt::Const::new(NameBuffer::<43, 44> { name: rt::chars(b"v8::internal::ExternalStringResourceWrapper") });

pub static GetTypename_CommandLineAPIData_buffer: rt::Const<NameBuffer<43, 44>> =
    rt::Const::new(NameBuffer::<43, 44> { name: rt::chars(b"v8_inspector::V8Console::CommandLineAPIData") });

pub static GetTypename_ChannelWrapper_buffer: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"v8_inspector::(anonymous namespace)::ChannelWrapper") });

pub static GetTypename_CppGCManagedWrapper_buffer: rt::Const<NameBuffer<33, 34>> =
    rt::Const::new(NameBuffer::<33, 34> { name: rt::chars(b"v8::internal::CppGCManagedWrapper") });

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

/// Trait that specifies how the garbage collector retrieves the name for a
/// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
pub type NameTrait_CompactableHolder_10 = NameTrait<CompactableHolder<10, 10>>;

#[cfg(feature = "unittests")]
pub type NameTrait_CompactableHolder_1 = NameTrait<CompactableHolder<1, 1>>;

#[cfg(feature = "unittests")]
pub type NameTrait_CompactableHolder_3 = NameTrait<CompactableHolder<3, 3>>;

#[cfg(feature = "unittests")]
pub type NameTrait_GCedWithInlinedArray_Large = NameTrait<GCedWithInlinedArray<SimpleGCed<131072>>>;

#[cfg(feature = "unittests")]
pub type NameTrait_GCedWithInlinedArray_Small = NameTrait<GCedWithInlinedArray<SimpleGCed<64>>>;

impl NameTrait<GCedBuffer> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c1033(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_77fad(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_77fad(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedBuffer(), name_was_hidden: false }
    }
}

impl NameTrait<CppGCManagedWrapper> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c0e3c(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fb0e0(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_fb0e0(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CppGCManagedWrapper(), name_was_hidden: false }
    }
}

impl NameTrait<EmbedderDataSlotWrapper> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_52d56(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_7ae65(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_7ae65(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_EmbedderDataSlotWrapper(), name_was_hidden: false }
    }
}

impl NameTrait<ExternalStringResourceWrapper> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4d714(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2810e(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2810e(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ExternalStringResourceWrapper(), name_was_hidden: false }
    }
}

impl NameTrait<MicrotaskQueue> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_779f5(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<WasmMemoryMapDescriptor> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_7a637(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<ChannelWrapper> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_986b1(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_35a73(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_35a73(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_ChannelWrapper(), name_was_hidden: false }
    }
}

impl NameTrait<TaskInfo> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_ddd53(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor_NameProvider_ptr(obj as *const NameProvider, name_retrieval_mode)
    }
}

impl NameTrait<V8Console_CommandLineAPIData> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_b968e(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8aeb1(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8aeb1(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_CommandLineAPIData(), name_was_hidden: false }
    }
}

impl NameTrait<V8Console_CommandLineAPIScope_Data> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_c338b(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_aea3b(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_aea3b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Data(), name_was_hidden: false }
    }
}

impl NameTrait<V8Console> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_4e266(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d5603(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d5603(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_V8Console(), name_was_hidden: false }
    }
}

impl<T: Copy> NameTrait<T> {
    #[inline]
    pub unsafe fn GetNameFor_NameProvider_ptr(
        name_provider: *const NameProvider,
        p2: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        // Objects inheriting from `NameProvider` are not considered unnamed as
        // users already provided a name for them.
        HeapObjectName {
            value: ((**(name_provider as *const *const NameProvider_vtable)).GetHumanReadableName)(name_provider),
            name_was_hidden: false,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6a183(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_18e83(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_0c993(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_a5f13(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_081e3(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_309fd(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e4671(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_71235(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_89a61(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_11553(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_bf8c5(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_2e6f7(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_8a637(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_6b853(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_a3701(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_4c0e7(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_4a85b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_b6a0d(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_ff14b(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_3dfd5(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_14559(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_82865(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_d513d(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_47b49(), name_was_hidden: false }
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_32f4b(), name_was_hidden: false }
    }

    #[cfg(feature = "tests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_40717(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_6db01(), name_was_hidden: false }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_e0ffb(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: internal_GetTypename_36_1ba8d(), name_was_hidden: false }
    }
}
