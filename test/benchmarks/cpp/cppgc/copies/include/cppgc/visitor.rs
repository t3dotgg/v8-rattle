// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::visitor::{RootVisitor, RootVisitor_vtable, Visitor, Visitor_vtable};
use crate::include::v8_source_location::SourceLocation;
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::member::{
    BasicMember_GCedWithMixin_bac0, BasicMember_Mixin_861e, BasicMember_TreeNode_411a,
};
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::persistent::{
    BasicPersistent_Holder_StrongPersistentPolicy, BasicPersistent_TreeNode_StrongPersistentPolicy,
};
use crate::test_::benchmarks::cpp::cppgc::copies::include::cppgc::trace_trait::{
    TraceTraitBase_GCedWithMixin, TraceTraitBase_Holder, TraceTraitBase_Mixin, TraceTraitBase_TreeNode,
};
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Mixin};

impl Visitor {
    // *
    // Trace method for Member.
    //
    // \param member Member reference retaining an object.
    #[inline]
    pub unsafe fn Trace_TreeNode(this: *mut Self, member: *const BasicMember_TreeNode_411a) {
        let value = BasicMember_TreeNode_411a::GetAtomic(member);
        Self::TraceImpl_TreeNode(this, value);
    }

    #[inline]
    pub unsafe fn Trace_GCedWithMixin(this: *mut Self, member: *const BasicMember_GCedWithMixin_bac0) {
        let value = BasicMember_GCedWithMixin_bac0::GetAtomic(member);
        Self::TraceImpl_GCedWithMixin(this, value);
    }

    #[inline]
    pub unsafe fn Trace_Mixin_BasicMember_Mixin_861e_ref(this: *mut Self, member: *const BasicMember_Mixin_861e) {
        let value = BasicMember_Mixin_861e::GetAtomic(member);
        Self::cppgc_TraceImpl_Mixin_Mixin_ptr_443_92f57(this, value);
    }

    #[inline]
    pub unsafe fn TraceImpl_TreeNode(this: *mut Self, t: *const TreeNode) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_TreeNode::GetTraceDescriptor(t as *const rt::c_void),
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
            TraceTraitBase_GCedWithMixin::GetTraceDescriptor(t as *const rt::c_void),
        );
    }

    #[inline]
    pub unsafe fn cppgc_TraceImpl_Mixin_Mixin_ptr_443_92f57(this: *mut Self, t: *const Mixin) {
        if t.is_null() {
            return;
        }
        ((**(this as *const *const Visitor_vtable)).Visit)(
            this,
            t as *const rt::c_void,
            TraceTraitBase_Mixin::GetTraceDescriptor(t as *const rt::c_void),
        );
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_d1be(this: *mut Self, p: *const BasicPersistent_TreeNode_StrongPersistentPolicy) {
        let object = Self::Extract_e380(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_TreeNode::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_1342(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ecf5(this: *mut Self, p: *const BasicPersistent_Holder_StrongPersistentPolicy) {
        let object = Self::Extract_47d2(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_Holder::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_9b15(p)),
        );
    }

    #[inline]
    pub unsafe fn Extract_e380(p: *const BasicPersistent_TreeNode_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_TreeNode_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_47d2(p: *const BasicPersistent_Holder_StrongPersistentPolicy) -> *const rt::c_void {
        BasicPersistent_Holder_StrongPersistentPolicy::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn ExtractLocation_1342(p: *const BasicPersistent_TreeNode_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_9b15(p: *const BasicPersistent_Holder_StrongPersistentPolicy) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }
}
