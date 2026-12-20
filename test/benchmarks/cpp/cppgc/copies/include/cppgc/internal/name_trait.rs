// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer_50, NameBuffer_51, heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::NameProvider_kHiddenName;
use crate::test_::shared::copies::include::cppgc::internal::name_trait::{NameBuffer_31, NameBuffer_46, NameBuffer_53};

pub unsafe fn GetTypename_TreeNode() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_TreeNode_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_GCedWithMixin() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_GCedWithMixin_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_Holder() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_Holder_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_LargeObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_LargeObject_buffer.p()).name as *const i8
}

pub unsafe fn GetTypename_TinyObject() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_TinyObject_buffer.p()).name as *const i8
}

// NameBuffer is an indirection that is needed to make sure that only a
// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_TreeNode_buffer: rt::Const<NameBuffer_31> =
    rt::Const::new(NameBuffer_31 { name: rt::chars(b"(anonymous namespace)::TreeNode") });

pub static GetTypename_TinyObject_buffer: rt::Const<NameBuffer_50> =
    rt::Const::new(NameBuffer_50 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TinyObject") });

pub static GetTypename_GCedWithMixin_buffer: rt::Const<NameBuffer_53> =
    rt::Const::new(NameBuffer_53 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::GCedWithMixin") });

pub static GetTypename_LargeObject_buffer: rt::Const<NameBuffer_51> =
    rt::Const::new(NameBuffer_51 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObject") });

pub static GetTypename_Holder_buffer: rt::Const<NameBuffer_46> =
    rt::Const::new(NameBuffer_46 { name: rt::chars(b"cppgc::internal::(anonymous namespace)::Holder") });

// Trait that specifies how the garbage collector retrieves the name for a
// given object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_TreeNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_GCedWithMixin {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_Holder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_LargeObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameTrait_TinyObject {
    pub _empty: u8,
}

impl NameTrait_TreeNode {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_GCedWithMixin {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_Holder {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_LargeObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_TinyObject {
    #[inline]
    pub unsafe fn GetName(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::GetNameFor(obj, name_retrieval_mode)
    }
}

impl NameTrait_TreeNode {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TreeNode(), name_was_hidden: false }
    }
}

impl NameTrait_GCedWithMixin {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_GCedWithMixin(), name_was_hidden: false }
    }
}

impl NameTrait_Holder {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_Holder(), name_was_hidden: false }
    }
}

impl NameTrait_LargeObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeObject(), name_was_hidden: false }
    }
}

impl NameTrait_TinyObject {
    #[inline]
    pub unsafe fn GetNameFor(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TinyObject(), name_was_hidden: false }
    }
}
