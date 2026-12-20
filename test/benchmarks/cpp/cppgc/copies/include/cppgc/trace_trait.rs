// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/trace-trait.h

use crate::include::cppgc::trace_trait::{TraceDescriptor, TraceTraitBase, internal_TraceTraitImpl_14d4b};
use crate::include::cppgc::visitor::Visitor;
use crate::test_::benchmarks::cpp::cppgc::allocation_perf::{LargeObject, TinyObject};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

impl TraceTraitBase<TreeNode> {
    /// *
    /// Accessor for retrieving a TraceDescriptor to process an object of type T.
    ///
    /// \param self The object to be processed.
    /// \returns a TraceDescriptor to process the object.
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_475fa(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<TreeNode>::internal_GetTraceDescriptor_void_ptr_c0acb(self_)
    }

    /// *
    /// Function invoking the tracing for an object of type T.
    ///
    /// \param visitor The visitor to dispatch to.
    /// \param self The object to invoke tracing on.
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_2f074(visitor: *mut Visitor, self_: *const rt::c_void) {
        TreeNode::Trace(self_ as *const TreeNode, visitor);
    }
}

impl TraceTraitBase<GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_a65ee(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<GCedWithMixin>::internal_GetTraceDescriptor_void_ptr_1b8fb(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_7f840(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<Holder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_50cf6(self_: *const rt::c_void) -> TraceDescriptor {
        internal_TraceTraitImpl_14d4b::<Holder>::internal_GetTraceDescriptor_void_ptr_d933e(self_)
    }

    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_b9b99(visitor: *mut Visitor, self_: *const rt::c_void) {
        Holder::Trace(self_ as *const Holder, visitor);
    }
}

impl TraceTraitBase<LargeObject> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_0a344(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl TraceTraitBase<TinyObject> {
    #[inline]
    pub unsafe fn internal_Trace_Visitor_ptr_void_ptr_f134b(visitor: *mut Visitor, self_: *const rt::c_void) {}
}

impl internal_TraceTraitImpl_14d4b<TreeNode> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_c0acb(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<TreeNode>::internal_Trace_Visitor_ptr_void_ptr_2f074),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<GCedWithMixin> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_1b8fb(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<GCedWithMixin>::internal_Trace_Visitor_ptr_void_ptr_7f840),
        }
    }
}

impl internal_TraceTraitImpl_14d4b<Holder> {
    #[inline]
    pub unsafe fn internal_GetTraceDescriptor_void_ptr_d933e(self_: *const rt::c_void) -> TraceDescriptor {
        TraceDescriptor {
            base_object_payload: self_,
            callback: Some(TraceTraitBase::<Holder>::internal_Trace_Visitor_ptr_void_ptr_b9b99),
        }
    }
}
