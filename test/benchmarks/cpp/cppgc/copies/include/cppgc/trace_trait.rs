// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, TraceTraitImpl};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

impl TraceTraitBase<TreeNode> {
    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_tree_node(visitor: *mut Visitor, self_: *const rt::c_void) {
        TreeNode::trace(self_ as *const TreeNode, visitor);
    }
}

impl TraceTraitBase<GCedWithMixin> {
    #[inline]
    pub unsafe fn trace_g_ced_with_mixin(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<Holder> {
    #[inline]
    pub unsafe fn trace_holder(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder::trace(self_ as *const Holder, visitor);
    }
}

impl TraceTraitBase<LargeObject> {
    #[inline]
    pub unsafe fn trace_large_object(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<TinyObject> {
    #[inline]
    pub unsafe fn trace_tiny_object(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitImpl<TreeNode> {
    #[inline]
    pub unsafe fn get_trace_descriptor_tree_node(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<TreeNode>::trace_tree_node) }
    }
}

impl TraceTraitImpl<GCedWithMixin> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_mixin(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMixin>::trace_g_ced_with_mixin),
        }
    }
}

impl TraceTraitImpl<Holder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_holder(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Holder>::trace_holder) }
    }
}
