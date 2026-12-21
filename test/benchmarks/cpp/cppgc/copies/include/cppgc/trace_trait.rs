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
use rt::{Place as _, Ptr, Text as _};

impl TraceTraitBase<TreeNode> {
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn trace_tree_node(visitor: Ptr<Visitor>, self_: Ptr<rt::c_void>) {
        self_.cast::<TreeNode>().trace(visitor);
    }

    pub unsafe fn trace_plain_tree_node(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_tree_node(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<GCedWithMixin> {
    pub unsafe fn trace_plain_g_ced_with_mixin(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<Holder> {
    pub unsafe fn trace_plain_holder(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace_visitor::<Holder>(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<LargeObject> {
    pub unsafe fn trace_plain_large_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitBase<TinyObject> {
    pub unsafe fn trace_plain_tiny_object(p0: *mut Visitor, p1: *const rt::c_void) {
        Self::trace(Ptr::new(p0), Ptr::new(p1))
    }
}

impl TraceTraitImpl<TreeNode> {
    #[inline]
    pub unsafe fn get_trace_descriptor_tree_node(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TreeNode>::trace_plain_tree_node),
        }
    }
}

impl TraceTraitImpl<GCedWithMixin> {
    #[inline]
    pub unsafe fn get_trace_descriptor_g_ced_with_mixin(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMixin>::trace_plain_g_ced_with_mixin),
        }
    }
}

impl TraceTraitImpl<Holder> {
    #[inline]
    pub unsafe fn get_trace_descriptor_holder(self_: Ptr<rt::c_void>) -> TraceDescriptor {
        TraceDescriptor { base_object_payload: self_, callback: Some(TraceTraitBase::<Holder>::trace_plain_holder) }
    }
}
