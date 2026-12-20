// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::PersistentRegion;
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::Holder;

/// The basic class from which all Persistent classes are generated.
impl rt::Destroy for BasicPersistent<TreeNode, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<TreeNode, StrongPersistentPolicy>) {
        BasicPersistent::<TreeNode, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Holder, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Holder, StrongPersistentPolicy>) {
        BasicPersistent::<Holder, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl BasicPersistent<TreeNode, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn ctor_TreeNode_ptr(this: *mut Self, raw: *mut TreeNode, loc: SourceLocation) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_bb2b4),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_bb2b4(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_d1be(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Holder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Holder_ptr_SourceLocation_c1df3(
        this: *mut Self,
        raw: *mut Holder,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a4064),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_a4064(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_ecf5(root_visitor, ptr as *const Self);
    }
}
