// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{
    HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait, heap_object_name_for_unnamed_object,
};
use crate::include::cppgc::name_provider::NameProvider_kHiddenName;
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

pub unsafe fn GetTypename_TreeNode() -> *const i8 {
    // NameBuffer is an indirection that is needed to make sure that only a
    // substring of __PRETTY_FUNCTION__ gets materialized in the binary.
    &raw const (*GetTypename_TreeNode_buffer.p()).name as *const i8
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

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GetTypename_TreeNode_buffer: rt::Const<NameBuffer<31, 32>> =
    rt::Const::new(NameBuffer::<31, 32> { name: rt::chars(b"(anonymous namespace)::TreeNode") });

pub static GetTypename_TinyObject_buffer: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TinyObject") });

pub static GetTypename_LargeObject_buffer: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObject") });

impl NameTrait<TreeNode> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_9bf04(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6c283(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_6c283(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TreeNode(), name_was_hidden: false }
    }
}

impl NameTrait<GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6c731(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_2dd7f(obj, name_retrieval_mode)
    }
}

impl NameTrait<Holder> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_6d1a4(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_40717(obj, name_retrieval_mode)
    }
}

impl NameTrait<LargeObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_0b713(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9c9e0(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_9c9e0(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_LargeObject(), name_was_hidden: false }
    }
}

impl NameTrait<TinyObject> {
    #[inline]
    pub unsafe fn internal_GetName_void_ptr_HeapObjectNameForUnnamedObject_39742(
        obj: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        Self::internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1a749(obj, name_retrieval_mode)
    }

    #[inline]
    pub unsafe fn internal_GetNameFor_void_ptr_HeapObjectNameForUnnamedObject_1a749(
        p1: *const rt::c_void,
        name_retrieval_mode: HeapObjectNameForUnnamedObject,
    ) -> HeapObjectName {
        if name_retrieval_mode == heap_object_name_for_unnamed_object::kUseHiddenName {
            return HeapObjectName { value: NameProvider_kHiddenName.p() as *const i8, name_was_hidden: true };
        }
        HeapObjectName { value: GetTypename_TinyObject(), name_was_hidden: false }
    }
}
