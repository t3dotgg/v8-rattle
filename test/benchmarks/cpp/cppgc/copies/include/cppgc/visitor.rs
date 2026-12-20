// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::internal::pointer_policies::StrongPersistentPolicy;
use crate::include::cppgc::member::{BasicMember_GCedWithMixin_bac0, BasicMember_TreeNode_411a};
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{RootVisitor, RootVisitor_vtable, Visitor, Visitor_vtable};
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Holder};

impl Visitor {
    /// *
    /// Trace method for Member.
    ///
    /// \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn Trace_TreeNode(this: *mut Self, member: *const BasicMember_TreeNode_411a) {
        let value = BasicMember_TreeNode_411a::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_TreeNode(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithMixin(this: *mut Self, member: *const BasicMember_GCedWithMixin_bac0) {
        let value = BasicMember_GCedWithMixin_bac0::internal_GetAtomic_const_35b4d(member);
        Self::TraceImpl_GCedWithMixin(this, value);
    }

    #[inline]
    pub unsafe fn TraceImpl_TreeNode(this: *mut Self, t: *const TreeNode) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<TreeNode>::internal_GetTraceDescriptor_void_ptr_475fa(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn TraceImpl_GCedWithMixin(this: *mut Self, t: *const GCedWithMixin) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase::<GCedWithMixin>::internal_GetTraceDescriptor_void_ptr_a65ee(t as *const rt::c_void),
        );
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_d1be(this: *mut Self, p: *const BasicPersistent<TreeNode, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<TreeNode, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<TreeNode>::internal_GetTraceDescriptor_void_ptr_475fa(object),
            rt::same_bytes(Self::ExtractLocation::<TreeNode, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ecf5(this: *mut Self, p: *const BasicPersistent<Holder, StrongPersistentPolicy>) {
        let object = Self::internal_Extract_T_515_30285::<Holder, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<Holder>::internal_GetTraceDescriptor_void_ptr_50cf6(object),
            rt::same_bytes(Self::ExtractLocation::<Holder, StrongPersistentPolicy>(p)),
        );
    }
}
