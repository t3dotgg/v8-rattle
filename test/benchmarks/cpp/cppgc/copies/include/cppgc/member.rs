// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::MemberBase_CompressedPointer;
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;
use crate::test_::benchmarks::cpp::cppgc::trace_perf::{GCedWithMixin, Mixin};

// The basic class from which all Member classes are 'generated'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_TreeNode_411a {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCedWithMixin_bac0 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Mixin_861e {
    pub base: MemberBase_CompressedPointer,
}

impl BasicMember_TreeNode_411a {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCedWithMixin_bac0 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithMixin) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_Mixin_861e {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Mixin) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_TreeNode_411a {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut TreeNode) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }

    #[inline(always)]
    pub unsafe fn to_TreeNode_ptr(this: *const Self) -> *mut TreeNode { Self::Get(this) }

    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut TreeNode {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut TreeNode
    }

    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCedWithMixin_bac0 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Mixin_861e {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_TreeNode_411a {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const TreeNode { Self::GetRawAtomic(this) as *const TreeNode }
}

impl BasicMember_GCedWithMixin_bac0 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithMixin {
        Self::GetRawAtomic(this) as *const GCedWithMixin
    }
}

impl BasicMember_Mixin_861e {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const Mixin { Self::GetRawAtomic(this) as *const Mixin }
}

impl BasicMember_TreeNode_411a {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut TreeNode) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}
