// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/name-trait.h

use crate::include::cppgc::internal::name_trait::{HeapObjectName, HeapObjectNameForUnnamedObject, NameBuffer, NameTrait};
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

/// NameBuffer is an indirection that is needed to make sure that only a
/// substring of __PRETTY_FUNCTION__ gets materialized in the binary.
pub static GET_TYPENAME_BUFFER_TREE_NODE: rt::Const<NameBuffer<31, 32>> =
    rt::Const::new(NameBuffer::<31, 32> { name: rt::chars(b"(anonymous namespace)::TreeNode") });

pub static GET_TYPENAME_BUFFER_TINY_OBJECT: rt::Const<NameBuffer<50, 51>> =
    rt::Const::new(NameBuffer::<50, 51> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::TinyObject") });

pub static GET_TYPENAME_BUFFER_LARGE_OBJECT: rt::Const<NameBuffer<51, 52>> =
    rt::Const::new(NameBuffer::<51, 52> { name: rt::chars(b"cppgc::internal::(anonymous namespace)::LargeObject") });

impl NameTrait<TreeNode> {
    pub unsafe fn get_name_plain_tree_node(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_2(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<GCedWithMixin> {
    pub unsafe fn get_name_plain_g_ced_with_mixin(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_31(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<Holder> {
    pub unsafe fn get_name_plain_holder(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_33(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<LargeObject> {
    pub unsafe fn get_name_plain_large_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_17(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}

impl NameTrait<TinyObject> {
    pub unsafe fn get_name_plain_tiny_object(p0: *const rt::c_void, p1: u8) -> HeapObjectName {
        Self::get_name_void_35(p0, HeapObjectNameForUnnamedObject::heap_object_name_for_unnamed_object(p1))
    }
}
